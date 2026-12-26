use crate::device::Port;
use crate::protocol::PROTOCOL_VERSION;
use serde_json::{json, Value};
use std::io;

pub fn send_event(
    port: &mut Port, kind: &str,
    request_id: Option<&str>, detail: Option<String>,
) -> io::Result<()> {
    send_value(port, &json!({
        "protocol": PROTOCOL_VERSION,
        "type": kind,
        "request_id": request_id,
        "detail": detail,
    }))
}

pub fn send_value(port: &mut Port, value: &Value) -> io::Result<()> {
    let mut frame = serde_json::to_vec(value).map_err(io::Error::other)?;
    frame.push(b'\n');
    port.write_all(&frame)
}
