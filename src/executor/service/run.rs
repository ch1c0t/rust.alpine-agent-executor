use crate::audit::AuditLog;
use crate::config::Config;
use serde_json::json;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;

use super::connect;

pub fn run(config: Config) -> io::Result<()> {
    fs::create_dir_all(&config.runs_dir)?;
    let mode = fs::Permissions::from_mode(0o700);
    fs::set_permissions(&config.runs_dir, mode)?;
    let mut audit = AuditLog::open(&config.audit_log)?;
    audit.record("executor_started", json!({
        "protocol": crate::protocol::PROTOCOL_VERSION,
        "port_name": config.port_name,
        "sysfs_root": config.sysfs_root,
        "dev_root": config.dev_root,
    }))?;
    loop {
        connect::wait(&config, &mut audit)?;
    }
}
