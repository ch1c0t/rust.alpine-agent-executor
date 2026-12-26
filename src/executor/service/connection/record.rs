use crate::audit::AuditLog;
use crate::device::DiscoveredPort;
use serde_json::json;
use std::io;

pub(super) fn connected(
    audit: &mut AuditLog, found: &DiscoveredPort,
) -> io::Result<()> {
    audit.record("device_connected", json!({
        "class_entry": found.class_entry,
        "device_path": found.device_path,
    }))
}

pub(super) fn disconnected(
    audit: &mut AuditLog, result: &io::Result<()>,
) -> io::Result<()> {
    audit.record("device_disconnected", json!({
        "reason": result.as_ref().err().map(ToString::to_string),
    }))
}
