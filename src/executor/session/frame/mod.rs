mod finish;
mod size;

use crate::audit::AuditLog;
use crate::config::Config;
use crate::device::Port;
use std::io;

pub(super) fn consume(
    port: &mut Port, config: &Config, audit: &mut AuditLog,
    byte: u8, buffer: &mut Vec<u8>, discard: &mut bool,
) -> io::Result<()> {
    if byte == b'\n' {
        finish::frame(port, config, audit, buffer, discard)?;
    } else if !*discard {
        buffer.push(byte);
        size::check(port, config, buffer, discard)?;
    }
    Ok(())
}
