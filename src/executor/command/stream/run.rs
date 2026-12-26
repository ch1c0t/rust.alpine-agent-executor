use crate::audit::AuditLog;
use crate::device::Port;
use crate::protocol::Request;
use std::io;
use std::process::Child;
use std::sync::mpsc::Receiver;

use super::{state::State, step};
use super::super::super::artifacts::RunArtifacts;
use super::super::output::Output;
use super::super::process::ProcessResult;

pub fn run(
    port: &mut Port, request: &Request, files: &mut RunArtifacts,
    id: &str, audit: &mut AuditLog, mut child: Child, pid: u32,
    receiver: Receiver<Output>,
) -> io::Result<ProcessResult> {
    let mut state = State::new(receiver, request.timeout());
    while !state.complete() {
        step::advance(port, files, id, audit, &mut child, &mut state)?;
    }
    if state.timed_out {
        audit.record("process_timed_out", serde_json::json!({
            "request_id": id, "pid": pid,
            "timeout_ms": request.timeout_ms,
        }))?;
    }
    let code = if state.timed_out {
        124
    } else {
        super::super::process::code(state.status.unwrap())
    };
    Ok(ProcessResult {
        exit_code: code, timed_out: state.timed_out, pid,
    })
}
