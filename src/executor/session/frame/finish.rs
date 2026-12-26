use crate::audit::AuditLog;
use crate::config::Config;
use crate::device::Port;
use std::io;

use super::super::request;

pub(super) fn frame(
    port: &mut Port, config: &Config, audit: &mut AuditLog,
    buffer: &mut Vec<u8>, discard: &mut bool,
) -> io::Result<()> {
    if *discard {
        *discard = false;
        buffer.clear();
    } else if !buffer.is_empty() {
        let bytes = std::mem::take(buffer);
        request::handle(port, config, audit, &bytes)?;
    }
    Ok(())
}
