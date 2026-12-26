use crate::executor::artifacts::RunArtifacts;
use crate::executor::command::process::ProcessResult;
use serde_json::{json, Value};

pub(super) fn value(
    id: &str,
    started: u128,
    files: &RunArtifacts,
    result: &ProcessResult,
    stdout: String,
    stderr: String,
) -> Value {
    let finished = crate::audit::timestamp_ms();
    json!({
        "protocol": crate::protocol::PROTOCOL_VERSION,
        "type": "command_finished", "request_id": id,
        "pid": result.pid, "started_at_unix_ms": started,
        "finished_at_unix_ms": finished,
        "duration_ms": finished.saturating_sub(started),
        "exit_code": result.exit_code, "timed_out": result.timed_out,
        "stdout_sha256": stdout, "stderr_sha256": stderr,
        "manifest_sha256": files.manifest_sha,
    })
}
