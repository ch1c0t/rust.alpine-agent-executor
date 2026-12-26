use crate::audit::AuditLog;
use crate::config::Config;
use crate::device::{DiscoveredPort, Port};
use crate::executor::session::serve_port;
use serde_json::json;
use std::io;
use std::thread;

pub(super) fn serve(
    found: DiscoveredPort, config: &Config, audit: &mut AuditLog,
) -> io::Result<()> {
    let mut port = match Port::open(&found.device_path) {
        Ok(port) => port,
        Err(error) => {
            let path = found.device_path.display();
            eprintln!("cannot open {path}: {error}");
            thread::sleep(config.scan_interval);
            return Ok(());
        }
    };
    audit.record("device_connected", json!({
        "class_entry": found.class_entry,
        "device_path": found.device_path,
    }))?;
    let result = serve_port(&mut port, config, audit);
    audit.record("device_disconnected", json!({
        "reason": result.as_ref().err().map(ToString::to_string),
    }))?;
    Ok(())
}
