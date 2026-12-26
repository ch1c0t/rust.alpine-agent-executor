use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Config {
    pub port_name: String,
    pub sysfs_root: PathBuf,
    pub dev_root: PathBuf,
    pub audit_log: PathBuf,
    pub runs_dir: PathBuf,
    pub scan_interval: Duration,
    pub max_frame_bytes: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port_name: "org.alpine.agent.exec.0".to_owned(),
            sysfs_root: PathBuf::from("/sys/class/virtio-ports"),
            dev_root: PathBuf::from("/dev"),
            audit_log: PathBuf::from("/var/log/alpine-agent-executor/audit.jsonl"),
            runs_dir: PathBuf::from("/var/lib/alpine-agent-executor/runs"),
            scan_interval: Duration::from_millis(250),
            max_frame_bytes: 1024 * 1024,
        }
    }
}

fn next_value(
    args: &mut impl Iterator<Item = String>,
    option: &str,
) -> Result<String, String> {
    args.next().ok_or_else(|| format!("missing value for {option}"))
}

pub fn parse_args<I>(args: I) -> Result<Option<Config>, String>
where
    I: IntoIterator<Item = String>,
{
    let mut config = Config::default();
    let mut args = args.into_iter();

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(None);
            }
            "--version" => {
                println!("{}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "--port-name" => config.port_name = next_value(&mut args, &argument)?,
            "--sysfs-root" => config.sysfs_root = PathBuf::from(next_value(&mut args, &argument)?),
            "--dev-root" => config.dev_root = PathBuf::from(next_value(&mut args, &argument)?),
            "--audit-log" => config.audit_log = PathBuf::from(next_value(&mut args, &argument)?),
            "--runs-dir" => config.runs_dir = PathBuf::from(next_value(&mut args, &argument)?),
            "--scan-interval-ms" => {
                let milliseconds = next_value(&mut args, &argument)?
                    .parse::<u64>()
                    .map_err(|_| "invalid --scan-interval-ms".to_owned())?;
                if milliseconds == 0 || milliseconds > 60_000 {
                    return Err("--scan-interval-ms must be 1..=60000".to_owned());
                }
                config.scan_interval = Duration::from_millis(milliseconds);
            }
            "--max-frame-bytes" => {
                let bytes = next_value(&mut args, &argument)?
                    .parse::<usize>()
                    .map_err(|_| "invalid --max-frame-bytes".to_owned())?;
                if !(1024..=16 * 1024 * 1024).contains(&bytes) {
                    return Err("--max-frame-bytes must be 1024..=16777216".to_owned());
                }
                config.max_frame_bytes = bytes;
            }
            _ => return Err(format!("unknown argument: {argument}")),
        }
    }

    if config.port_name.trim().is_empty()
        || config.port_name.contains('\n')
        || config.port_name.contains('\0')
    {
        return Err("--port-name must be a non-empty single-line name".to_owned());
    }

    Ok(Some(config))
}

fn print_help() {
    println!(
        "alpine-agent-executor [OPTIONS]\n\
         \n\
         Wait for a named virtio-serial port and execute JSONL requests.\n\
         \n\
         --port-name NAME          Port name (default: org.alpine.agent.exec.0)\n\
         --sysfs-root PATH         Virtio port sysfs root\n\
         --dev-root PATH           Device node directory\n\
         --audit-log PATH          Append-only JSONL audit log\n\
         --runs-dir PATH           Per-request output and manifest directory\n\
         --scan-interval-ms N      Hot-plug scan interval (default: 250)\n\
         --max-frame-bytes N       Maximum request frame size (default: 1048576)\n\
         -h, --help                Show this help\n\
         --version                 Show version"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_overrides() {
        let config = parse_args([
            "--port-name".to_owned(),
            "org.test.exec".to_owned(),
            "--scan-interval-ms".to_owned(),
            "10".to_owned(),
        ])
        .unwrap()
        .unwrap();
        assert_eq!(config.port_name, "org.test.exec");
        assert_eq!(config.scan_interval, Duration::from_millis(10));
    }

    #[test]
    fn rejects_zero_scan_interval() {
        let result = parse_args(["--scan-interval-ms".to_owned(), "0".to_owned()]);
        assert!(result.is_err());
    }
}
