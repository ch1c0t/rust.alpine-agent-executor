use crate::audit::AuditLog;
use crate::device::Port;
use crate::executor::events::send_event;
use std::io;

pub(super) fn json(
    port: &mut Port, audit: &mut AuditLog, error: serde_json::Error,
) -> io::Result<()> {
    let message = format!("invalid JSON request: {error}");
    send_event(port, "request_rejected", None, Some(message.clone()))?;
    audit.record("request_rejected", serde_json::json!({
        "reason": "invalid_json", "error": message,
    }))
}

pub(super) fn invalid(
    port: &mut Port, audit: &mut AuditLog, id: &str, error: String,
) -> io::Result<()> {
    send_event(port, "request_rejected", Some(id), Some(error.clone()))?;
    audit.record("request_rejected", serde_json::json!({
        "request_id": id, "reason": error,
    }))
}
