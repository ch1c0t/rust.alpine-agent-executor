use crate::audit::AuditLog;
use crate::config::Config;
use crate::device::Port;
use std::io;

use super::frame;

pub fn serve_port(
    port: &mut Port, config: &Config, audit: &mut AuditLog,
) -> io::Result<()> {
    let mut buffer = Vec::new();
    let mut discard = false;
    loop {
        match port.read_available(config.scan_interval)? {
            Some(chunk) => {
                for byte in chunk {
                    frame::consume(
                        port, config, audit, byte,
                        &mut buffer, &mut discard,
                    )?;
                }
            }
            None if port.is_disconnected()? => {
                return Err(io::Error::new(
                    io::ErrorKind::NotConnected, "device disconnected",
                ));
            }
            None => {}
        }
    }
}
