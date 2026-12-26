mod disconnect;
mod process;
mod receive;

use crate::audit::AuditLog;
use crate::device::Port;

use super::state::State;
use super::super::super::artifacts::RunArtifacts;

pub(super) fn advance(
    port: &mut Port, files: &mut RunArtifacts, id: &str,
    audit: &mut AuditLog, child: &mut std::process::Child,
    state: &mut State,
) -> std::io::Result<()> {
    disconnect::check(port, id, audit, child)?;
    process::check(child, state)?;
    receive::read(port, files, id, state)
}
