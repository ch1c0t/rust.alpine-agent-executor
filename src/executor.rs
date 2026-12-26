use crate::audit::{timestamp_ms, AuditLog};
use crate::config::Config;
use crate::device::{discover_port, Port};
use crate::protocol::{Request, PROTOCOL_VERSION};
use base64::Engine;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

enum Output {
    Bytes(&'static str, Vec<u8>),
    Done,
}

pub fn run(config: Config) -> io::Result<()> {
    fs::create_dir_all(&config.runs_dir)?;
    fs::set_permissions(
        &config.runs_dir,
        fs::Permissions::from_mode(0o700),
    )?;
    let mut audit = AuditLog::open(&config.audit_log)?;
    audit.record("executor_started", json!({
        "protocol": PROTOCOL_VERSION,
        "port_name": config.port_name,
        "sysfs_root": config.sysfs_root,
        "dev_root": config.dev_root,
    }))?;

    loop {
        let discovered = match discover_port(
            &config.sysfs_root,
            &config.dev_root,
            &config.port_name,
        ) {
            Ok(discovered) => discovered,
            Err(error) => {
                eprintln!("virtio port scan failed: {error}");
                thread::sleep(config.scan_interval);
                continue;
            }
        };

        let Some(discovered) = discovered else {
            thread::sleep(config.scan_interval);
            continue;
        };

        match Port::open(&discovered.device_path) {
            Ok(mut port) => {
                audit.record("device_connected", json!({
                    "class_entry": discovered.class_entry,
                    "device_path": discovered.device_path,
                }))?;
                let result = serve_port(&mut port, &config, &mut audit);
                audit.record("device_disconnected", json!({
                    "class_entry": discovered.class_entry,
                    "device_path": discovered.device_path,
                    "reason": result.as_ref().err().map(ToString::to_string),
                }))?;
            }
            Err(error) => {
                eprintln!(
                    "cannot open {}: {error}",
                    discovered.device_path.display()
                );
                thread::sleep(config.scan_interval);
            }
        }
    }
}

fn serve_port(
    port: &mut Port,
    config: &Config,
    audit: &mut AuditLog,
) -> io::Result<()> {
    let mut buffer = Vec::new();
    let mut discard_frame = false;
    loop {
        let Some(chunk) = port.read_available(config.scan_interval)? else {
            if port.is_disconnected()? {
                return Err(disconnected());
            }
            continue;
        };

        for byte in chunk {
            if byte == b'\n' {
                if discard_frame {
                    discard_frame = false;
                    buffer.clear();
                    continue;
                }
                let frame = std::mem::take(&mut buffer);
                if !frame.is_empty() {
                    handle_frame(port, config, audit, &frame)?;
                }
            } else if !discard_frame {
                buffer.push(byte);
                if buffer.len() > config.max_frame_bytes {
                    send_event(
                        port,
                        "protocol_error",
                        None,
                        Some("request frame exceeds configured maximum".to_owned()),
                    )?;
                    buffer.clear();
                    discard_frame = true;
                }
            }
        }
    }
}

fn handle_frame(
    port: &mut Port,
    config: &Config,
    audit: &mut AuditLog,
    frame: &[u8],
) -> io::Result<()> {
    let request: Request = match serde_json::from_slice(frame) {
        Ok(request) => request,
        Err(error) => {
            send_event(
                port,
                "request_rejected",
                None,
                Some(format!("invalid JSON request: {error}")),
            )?;
            audit.record("request_rejected", json!({
                "reason": "invalid_json",
                "error": error.to_string(),
            }))?;
            return Ok(());
        }
    };

    let request_id = request.request_id.clone();
    if let Err(error) = request.validate() {
        send_event(
            port,
            "request_rejected",
            Some(&request_id),
            Some(error.clone()),
        )?;
        audit.record("request_rejected", json!({
            "request_id": request_id,
            "reason": error,
        }))?;
        return Ok(());
    }

    execute_request(port, config, audit, request)
}

fn execute_request(
    port: &mut Port,
    config: &Config,
    audit: &mut AuditLog,
    request: Request,
) -> io::Result<()> {
    let request_id = request.request_id.clone();
    let run_dir = create_run_directory(&config.runs_dir, &request_id)?;
    let manifest_path = run_dir.join("request.json");
    let stdout_path = run_dir.join("stdout.bin");
    let stderr_path = run_dir.join("stderr.bin");
    let started = timestamp_ms();

    let manifest = json!({
        "protocol": request.protocol,
        "request_id": request.request_id,
        "started_at_unix_ms": started,
        "executable": request.executable,
        "args": request.args,
        "environment_keys": request.environment_keys(),
        "cwd": request.cwd,
        "timeout_ms": request.timeout_ms,
    });
    write_json(&manifest_path, &manifest)?;
    let manifest_digest = sha256(
        &serde_json::to_vec(&manifest).map_err(io::Error::other)?
    );

    audit.record("command_accepted", json!({
        "request_id": request_id,
        "manifest_sha256": manifest_digest,
        "executable": request.executable,
        "args": request.args,
        "environment_keys": request.environment_keys(),
        "cwd": request.cwd,
        "timeout_ms": request.timeout_ms,
    }))?;

    send_event(port, "command_started", Some(&request_id), None)?;

    let mut stdout_file = create_output(&stdout_path)?;
    let mut stderr_file = create_output(&stderr_path)?;
    let (status, timed_out, pid) = match spawn_and_stream(
        port,
        &request,
        &mut stdout_file,
        &mut stderr_file,
        &request_id,
        audit,
    ) {
        Ok(result) => result,
        Err(error) if error.kind() == io::ErrorKind::NotFound
            || error.kind() == io::ErrorKind::PermissionDenied
            || error.kind() == io::ErrorKind::InvalidInput =>
        {
            let finished = timestamp_ms();
            let result = json!({
                "protocol": PROTOCOL_VERSION,
                "type": "command_finished",
                "request_id": request_id,
                "pid": Value::Null,
                "started_at_unix_ms": started,
                "finished_at_unix_ms": finished,
                "duration_ms": finished.saturating_sub(started),
                "exit_code": 127,
                "timed_out": false,
                "error": error.to_string(),
                "stdout_sha256": hash_file(&stdout_path)?,
                "stderr_sha256": hash_file(&stderr_path)?,
                "manifest_sha256": manifest_digest,
            });
            write_json(&run_dir.join("result.json"), &result)?;
            audit.record("command_start_failed", result.clone())?;
            return send_value(port, &result);
        }
        Err(error) => return Err(error),
    };

    stdout_file.sync_all()?;
    stderr_file.sync_all()?;
    stdout_file.sync_all()?;
    stderr_file.sync_all()?;
    let stdout_digest = hash_file(&stdout_path)?;
    let stderr_digest = hash_file(&stderr_path)?;
    let finished = timestamp_ms();
    let result = json!({
        "protocol": PROTOCOL_VERSION,
        "type": "command_finished",
        "request_id": request_id,
        "pid": pid,
        "started_at_unix_ms": started,
        "finished_at_unix_ms": finished,
        "duration_ms": finished.saturating_sub(started),
        "exit_code": status,
        "timed_out": timed_out,
        "stdout_sha256": stdout_digest,
        "stderr_sha256": stderr_digest,
        "manifest_sha256": manifest_digest,
    });
    write_json(&run_dir.join("result.json"), &result)?;
    audit.record("command_finished", result.clone())?;
    send_value(port, &result)
}

fn spawn_and_stream(
    port: &mut Port,
    request: &Request,
    stdout_file: &mut File,
    stderr_file: &mut File,
    request_id: &str,
    audit: &mut AuditLog,
) -> io::Result<(i32, bool, u32)> {
    let mut command = Command::new(&request.executable);
    command
        .args(&request.args)
        .env_clear()
        .env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
        .envs(&request.env)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(cwd) = &request.cwd {
        command.current_dir(cwd);
    }
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }

    let mut child = command.spawn()?;
    let pid = child.id();
    let stdout = child.stdout.take().expect("stdout pipe configured");
    let stderr = child.stderr.take().expect("stderr pipe configured");
    let (sender, receiver) = mpsc::channel();
    spawn_reader(stdout, "stdout", sender.clone());
    spawn_reader(stderr, "stderr", sender.clone());
    drop(sender);

    if let Err(error) = audit.record("process_started", json!({
        "request_id": request_id,
        "pid": pid,
        "executable": request.executable,
        "args": request.args,
        "uid": unsafe { libc::getuid() },
        "euid": unsafe { libc::geteuid() },
        "gid": unsafe { libc::getgid() },
        "egid": unsafe { libc::getegid() },
    })) {
        let _ = terminate_child(&mut child);
        return Err(error);
    }

    let deadline = Instant::now() + request.timeout();
    let mut completed_readers = 0;
    let mut exit_status = None;
    let mut timed_out = false;

    loop {
        if port.is_disconnected()? {
            let _ = terminate_child(&mut child);
            audit.record("process_interrupted", json!({
                "request_id": request_id,
                "pid": pid,
                "reason": "virtio_device_disconnected",
            }))?;
            return Err(disconnected());
        }

        if exit_status.is_none() {
            match child.try_wait()? {
                Some(status) => exit_status = Some(status),
                None if Instant::now() >= deadline => {
                    timed_out = true;
                    exit_status = Some(terminate_child(&mut child)?);
                }
                None => {}
            }
        }

        match receiver.recv_timeout(Duration::from_millis(20)) {
            Ok(Output::Bytes(stream, bytes)) => {
                let output_file = if stream == "stdout" {
                    &mut *stdout_file
                } else {
                    &mut *stderr_file
                };
                output_file.write_all(&bytes)?;
                output_file.flush()?;
                send_value(port, &json!({
                    "protocol": PROTOCOL_VERSION,
                    "type": "output",
                    "request_id": request_id,
                    "stream": stream,
                    "data_base64": base64::engine::general_purpose::STANDARD.encode(&bytes),
                }))?;
            }
            Ok(Output::Done) => completed_readers += 1,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }

        if exit_status.is_some() && completed_readers == 2 {
            break;
        }
    }

    let code = if timed_out {
        124
    } else {
        exit_status
            .and_then(|status| {
                status.code().or_else(|| status.signal().map(|signal| 128 + signal))
            })
            .unwrap_or(1)
    };
    if timed_out {
        audit.record("process_timed_out", json!({
            "request_id": request_id,
            "pid": pid,
            "timeout_ms": request.timeout_ms,
        }))?;
    }

    Ok((code, timed_out, pid))
}

fn spawn_reader<R: io::Read + Send + 'static>(
    mut reader: R,
    stream: &'static str,
    sender: mpsc::Sender<Output>,
) {
    thread::spawn(move || {
        let mut buffer = vec![0_u8; 8192];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => {
                    if sender
                        .send(Output::Bytes(stream, buffer[..count].to_vec()))
                        .is_err()
                    {
                        return;
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        let _ = sender.send(Output::Done);
    });
}

fn send_event(
    port: &mut Port,
    kind: &str,
    request_id: Option<&str>,
    detail: Option<String>,
) -> io::Result<()> {
    send_value(port, &json!({
        "protocol": PROTOCOL_VERSION,
        "type": kind,
        "request_id": request_id,
        "detail": detail,
    }))
}

fn send_value(port: &mut Port, value: &Value) -> io::Result<()> {
    let mut frame = serde_json::to_vec(value).map_err(io::Error::other)?;
    frame.push(b'\n');
    port.write_all(&frame)
}

fn create_run_directory(root: &Path, request_id: &str) -> io::Result<PathBuf> {
    for suffix in 0..1000_u16 {
        let name = if suffix == 0 {
            format!("{request_id}-{}", timestamp_ms())
        } else {
            format!("{request_id}-{}-{suffix}", timestamp_ms())
        };
        let path = root.join(name);
        match fs::create_dir(&path) {
            Ok(()) => {
                fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
                return Ok(path);
            },
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not allocate a unique run directory",
    ))
}

fn create_output(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)
}

fn write_json(path: &Path, value: &Value) -> io::Result<()> {
    let mut file = create_output(path)?;
    serde_json::to_writer_pretty(&mut file, value).map_err(io::Error::other)?;
    file.write_all(b"\n")?;
    file.sync_all()
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn hash_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 16 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn terminate_child(child: &mut Child) -> io::Result<std::process::ExitStatus> {
    let process_group = -(child.id() as i32);
    unsafe {
        libc::kill(process_group, libc::SIGKILL);
    }
    let _ = child.kill();
    child.wait()
}

fn disconnected() -> io::Error {
    io::Error::new(
        io::ErrorKind::NotConnected,
        "virtio-serial device disconnected",
    )
}
