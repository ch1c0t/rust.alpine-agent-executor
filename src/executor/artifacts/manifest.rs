use crate::protocol::Request;
use serde_json::json;
use std::io;
use std::path::Path;

use super::files::write_json;
use super::hash::sha256;

pub(super) fn write(
    path: &Path, request: &Request, started: u128,
) -> io::Result<String> {
    let value = json!({
        "protocol": request.protocol,
        "request_id": request.request_id,
        "started_at_unix_ms": started,
        "executable": request.executable,
        "args": request.args,
        "environment_keys": request.environment_keys(),
        "cwd": request.cwd,
        "timeout_ms": request.timeout_ms,
    });
    write_json(path, &value)?;
    let bytes = serde_json::to_vec(&value).map_err(io::Error::other)?;
    Ok(sha256(&bytes))
}
