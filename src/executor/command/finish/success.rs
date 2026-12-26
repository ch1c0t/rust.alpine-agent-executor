use crate::audit::AuditLog;
use crate::device::Port;
use crate::executor::events::send_value;
use std::io;

use super::super::super::artifacts::{
    hash_file, write_json, RunArtifacts,
};
use super::super::process::ProcessResult;
use super::completion;

pub fn success(
    port: &mut Port,
    audit: &mut AuditLog,
    id: String,
    started: u128,
    mut files: RunArtifacts,
    result: ProcessResult,
) -> io::Result<()> {
    files.stdout.sync_all()?;
    files.stderr.sync_all()?;
    let stdout = hash_file(&files.stdout_path)?;
    let stderr = hash_file(&files.stderr_path)?;
    let value = completion::value(
        &id, started, &files, &result, stdout, stderr,
    );
    write_json(&files.directory.join("result.json"), &value)?;
    audit.record("command_finished", value.clone())?;
    send_value(port, &value)
}
