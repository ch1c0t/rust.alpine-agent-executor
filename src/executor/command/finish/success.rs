use crate::audit::AuditLog;
use crate::device::Port;
use crate::executor::events::send_value;
use serde_json::json;
use std::io;

use super::super::super::artifacts::hash_file;
use super::super::super::artifacts::write_json;
use super::super::super::artifacts::RunArtifacts;
use super::super::process::ProcessResult;

pub fn success(
    port: &mut Port,
    audit: &mut AuditLog,
    id: String,
    started: u128,
    files: RunArtifacts,
    result: ProcessResult,
) -> io::Result<()> {
    files.stdout.sync_all()?;
    files.stderr.sync_all()?;
    let stdout = hash_file(&files.stdout_path)?;
    let stderr = hash_file(&files.stderr_path)?;
    let finished = crate::audit::timestamp_ms();
    let value = json!({
        "protocol": crate::protocol::PROTOCOL_VERSION,
        "type": "command_finished", "request_id": id,
        "pid": result.pid, "started_at_unix_ms": started,
        "finished_at_unix_ms": finished,
        "duration_ms": finished.saturating_sub(started),
        "exit_code": result.exit_code, "timed_out": result.timed_out,
        "stdout_sha256": stdout, "stderr_sha256": stderr,
        "manifest_sha256": files.manifest_sha,
    });
    write_json(&files.directory.join("result.json"), &value)?;
    audit.record("command_finished", value.clone())?;
    send_value(port, &value)
}
