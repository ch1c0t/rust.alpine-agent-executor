use crate::audit::AuditLog;
use crate::device::Port;
use crate::executor::events::send_value;
use std::io;

use super::super::super::artifacts::write_json;
use super::super::super::artifacts::RunArtifacts;
use super::failed_value;

pub fn is_start_error(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound
            | io::ErrorKind::PermissionDenied
            | io::ErrorKind::InvalidInput
    )
}

pub fn start_failed(
    port: &mut Port, audit: &mut AuditLog, id: String,
    started: u128, files: RunArtifacts, error: io::Error,
) -> io::Result<()> {
    let value = failed_value::build(&id, started, &files, &error)?;
    write_json(&files.directory.join("result.json"), &value)?;
    audit.record("command_start_failed", value.clone())?;
    send_value(port, &value)
}
