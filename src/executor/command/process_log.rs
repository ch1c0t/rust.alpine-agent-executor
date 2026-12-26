use crate::audit::AuditLog;
use crate::protocol::Request;
use std::io;

pub(super) fn record(
    audit: &mut AuditLog, request: &Request, id: &str, pid: u32,
) -> io::Result<()> {
    audit.record("process_started", serde_json::json!({
        "request_id": id, "pid": pid,
        "executable": request.executable, "args": request.args,
        "uid": unsafe { libc::getuid() },
        "euid": unsafe { libc::geteuid() },
        "gid": unsafe { libc::getgid() },
        "egid": unsafe { libc::getegid() },
    }))
}
