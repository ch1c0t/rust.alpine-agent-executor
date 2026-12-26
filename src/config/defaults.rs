use super::Config;
use std::path::PathBuf;
use std::time::Duration;

impl Default for Config {
    fn default() -> Self {
        Self {
            port_name: "org.alpine.agent.exec.0".to_owned(),
            sysfs_root: PathBuf::from("/sys/class/virtio-ports"),
            dev_root: PathBuf::from("/dev"),
            audit_log: PathBuf::from(
                "/var/log/alpine-agent-executor/audit.jsonl",
            ),
            runs_dir: PathBuf::from(
                "/var/lib/alpine-agent-executor/runs",
            ),
            scan_interval: Duration::from_millis(250),
            max_frame_bytes: 1024 * 1024,
        }
    }
}
