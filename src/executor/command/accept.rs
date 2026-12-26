use crate::audit::AuditLog;
use crate::protocol::Request;
use std::io;

pub(super) fn record(
    audit: &mut AuditLog, id: &str, request: &Request, digest: &str,
) -> io::Result<()> {
    audit.record("command_accepted", serde_json::json!({
        "request_id": id, "manifest_sha256": digest,
        "executable": request.executable, "args": request.args,
        "environment_keys": request.environment_keys(),
        "cwd": request.cwd, "timeout_ms": request.timeout_ms,
    }))
}
