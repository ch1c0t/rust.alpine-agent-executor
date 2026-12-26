use crate::audit::AuditLog;
use crate::protocol::Request;
use std::io;

use super::state::State;
use super::super::process::{code, ProcessResult};

pub(super) fn complete(
    audit: &mut AuditLog,
    request: &Request,
    id: &str,
    pid: u32,
    state: &State,
) -> io::Result<ProcessResult> {
    if state.timed_out {
        audit.record("process_timed_out", serde_json::json!({
            "request_id": id, "pid": pid,
            "timeout_ms": request.timeout_ms,
        }))?;
    }
    let exit_code = if state.timed_out {
        124
    } else {
        code(state.status.unwrap())
    };
    Ok(ProcessResult {
        exit_code,
        timed_out: state.timed_out,
        pid,
    })
}
