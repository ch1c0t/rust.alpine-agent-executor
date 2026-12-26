use crate::audit::AuditLog;
use crate::config::Config;
use crate::device::Port;
use std::io;

use super::input;

pub fn serve_port(
    port: &mut Port, config: &Config, audit: &mut AuditLog,
) -> io::Result<()> {
    let mut buffer = Vec::new();
    let mut discard = false;
    loop {
        input::read(port, config, audit, &mut buffer, &mut discard)?;
    }
}
