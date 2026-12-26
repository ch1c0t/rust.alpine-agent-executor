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
