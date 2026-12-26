use crate::audit::AuditLog;
use crate::device::Port;
use std::io;
use std::process::Child;

use super::super::super::process;

pub(super) fn check(
    port: &Port, id: &str, audit: &mut AuditLog, child: &mut Child,
) -> io::Result<()> {
    if !port.is_disconnected()? {
        return Ok(());
    }
    let _ = process::terminate(child);
    audit.record("process_interrupted", serde_json::json!({
        "request_id": id, "pid": child.id(),
        "reason": "virtio_device_disconnected",
    }))?;
    Err(io::Error::new(
        io::ErrorKind::NotConnected, "virtio device disconnected",
    ))
}
