use crate::audit::AuditLog;
use crate::config::Config;
use crate::device::Port;
use crate::executor::command::execute_request;
use crate::protocol::Request;
use std::io;

use super::reject;

pub(super) fn handle(
    port: &mut Port, config: &Config, audit: &mut AuditLog,
    frame: &[u8],
) -> io::Result<()> {
    let request: Request = match serde_json::from_slice(frame) {
        Ok(request) => request,
        Err(error) => return reject::json(port, audit, error),
    };
    if let Err(error) = request.validate() {
        return reject::invalid(port, audit, &request.request_id, error);
    }
    execute_request(port, config, audit, request)
}
