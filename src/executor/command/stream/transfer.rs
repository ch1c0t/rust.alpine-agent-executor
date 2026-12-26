use crate::device::Port;
use crate::executor::events::send_value;
use crate::protocol::PROTOCOL_VERSION;
use serde_json::json;
use std::io::Write;
use base64::Engine;

use super::super::super::artifacts::RunArtifacts;

pub(super) fn write_chunk(
    port: &mut Port, files: &mut RunArtifacts,
    id: &str, stream: &str, bytes: &[u8],
) -> std::io::Result<()> {
    let file = if stream == "stdout" { &mut files.stdout }
        else { &mut files.stderr };
    file.write_all(bytes)?;
    file.flush()?;
    let encoded = base64::engine::general_purpose::STANDARD
        .encode(bytes);
    send_value(port, &json!({
        "protocol": PROTOCOL_VERSION,
        "type": "output", "request_id": id,
        "stream": stream, "data_base64": encoded,
    }))
}
