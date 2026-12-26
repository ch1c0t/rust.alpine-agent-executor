use crate::config::Config;
use crate::device::Port;
use crate::executor::events::send_event;
use std::io;

pub(super) fn check(
    port: &mut Port, config: &Config,
    buffer: &mut Vec<u8>, discard: &mut bool,
) -> io::Result<()> {
    if buffer.len() > config.max_frame_bytes {
        send_event(
            port, "protocol_error", None, Some("frame too large".into()),
        )?;
        buffer.clear();
        *discard = true;
    }
    Ok(())
}
