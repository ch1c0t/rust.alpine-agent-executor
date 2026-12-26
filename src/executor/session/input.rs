use crate::audit::AuditLog;
use crate::config::Config;
use crate::device::Port;
use std::io;

use super::frame;

pub(super) fn read(
    port: &mut Port,
    config: &Config,
    audit: &mut AuditLog,
    buffer: &mut Vec<u8>,
    discard: &mut bool,
) -> io::Result<()> {
    match port.read_available(config.scan_interval)? {
        Some(chunk) => {
            for byte in chunk {
                frame::consume(
                    port, config, audit, byte, buffer, discard,
                )?;
            }
            Ok(())
        }
        None if port.is_disconnected()? => {
            Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "device disconnected",
            ))
        }
        None => Ok(()),
    }
}
