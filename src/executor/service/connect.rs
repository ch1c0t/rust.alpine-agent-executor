use crate::audit::AuditLog;
use crate::config::Config;
use crate::device::discover_port;
use std::thread;

use super::connection;

pub(super) fn wait(
    config: &Config, audit: &mut AuditLog,
) -> std::io::Result<()> {
    let found = discover_port(
        &config.sysfs_root, &config.dev_root, &config.port_name,
    );
    match found {
        Ok(Some(port)) => connection::serve(port, config, audit),
        Ok(None) => pause(config),
        Err(error) => {
            eprintln!("virtio port scan failed: {error}");
            pause(config)
        }
    }
}

fn pause(config: &Config) -> std::io::Result<()> {
    thread::sleep(config.scan_interval);
    Ok(())
}
