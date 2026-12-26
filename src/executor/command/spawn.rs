use crate::audit::AuditLog;
use crate::device::Port;
use crate::protocol::Request;
use std::io;

use super::{launch, output, process, process_log, stream};
use super::super::artifacts::RunArtifacts;
use super::process::ProcessResult;

pub(super) fn run(
    port: &mut Port, request: &Request, files: &mut RunArtifacts,
    id: &str, audit: &mut AuditLog,
) -> io::Result<ProcessResult> {
    let mut child = launch::launch(request)?;
    let pid = child.id();
    let receiver = output::start(&mut child);
    if let Err(error) = process_log::record(audit, request, id, pid) {
        let _ = process::terminate(&mut child);
        return Err(error);
    }
    stream::run(port, request, files, id, audit, child, pid, receiver)
}
