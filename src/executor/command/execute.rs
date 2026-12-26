use crate::audit::{AuditLog, timestamp_ms};
use crate::config::Config;
use crate::device::Port;
use crate::executor::events::send_event;
use crate::protocol::Request;
use std::io;

use super::{accept, finish, spawn};
use super::super::artifacts::RunArtifacts;

pub fn execute_request(
    port: &mut Port, config: &Config,
    audit: &mut AuditLog, request: Request,
) -> io::Result<()> {
    let id = request.request_id.clone();
    let started = timestamp_ms();
    let mut files = RunArtifacts::create(
        &config.runs_dir, &request, started,
    )?;
    accept::record(audit, &id, &request, &files.manifest_sha)?;
    send_event(port, "command_started", Some(&id), None)?;
    let result = spawn::run(port, &request, &mut files, &id, audit);
    match result {
        Ok(result) => finish::success(
            port, audit, id, started, files, result,
        ),
        Err(error) if finish::is_start_error(&error) => {
            finish::start_failed(port, audit, id, started, files, error)
        }
        Err(error) => Err(error),
    }
}
