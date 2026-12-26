use crate::audit::AuditLog;
use crate::config::Config;
use crate::device::DiscoveredPort;
use crate::executor::session::serve_port;
use std::io;

use super::{open, record};

pub(in crate::executor::service) fn serve(
    found: DiscoveredPort, config: &Config, audit: &mut AuditLog,
) -> io::Result<()> {
    let Some(mut port) = open::port(&found, config) else {
        return Ok(());
    };
    record::connected(audit, &found)?;
    let result = serve_port(&mut port, config, audit);
    record::disconnected(audit, &result)?;
    Ok(())
}
