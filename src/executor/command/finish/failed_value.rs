use super::super::super::artifacts::hash_file;
use super::super::super::artifacts::RunArtifacts;
use serde_json::{json, Value};
use std::io;

pub(super) fn build(
    id: &str, started: u128, files: &RunArtifacts, error: &io::Error,
) -> io::Result<Value> {
    let finished = crate::audit::timestamp_ms();
    Ok(json!({
        "protocol": crate::protocol::PROTOCOL_VERSION,
        "type": "command_finished", "request_id": id,
        "pid": null, "started_at_unix_ms": started,
        "finished_at_unix_ms": finished,
        "duration_ms": finished.saturating_sub(started),
        "exit_code": 127, "timed_out": false,
        "error": error.to_string(),
        "stdout_sha256": hash_file(&files.stdout_path)?,
        "stderr_sha256": hash_file(&files.stderr_path)?,
        "manifest_sha256": files.manifest_sha,
    }))
}
