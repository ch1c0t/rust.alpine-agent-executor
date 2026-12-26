use crate::device::Port;
use std::io;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use super::super::state::State;
use super::super::transfer;
use super::super::super::super::artifacts::RunArtifacts;
use crate::executor::command::output::Output;

pub(super) fn read(
    port: &mut Port, files: &mut RunArtifacts,
    id: &str, state: &mut State,
) -> io::Result<()> {
    match state.receiver.recv_timeout(Duration::from_millis(20)) {
        Ok(Output::Bytes(stream, bytes)) => {
            transfer::write_chunk(port, files, id, stream, &bytes)?;
        }
        Ok(Output::Done) => state.completed_readers += 1,
        Err(RecvTimeoutError::Timeout) => {}
        Err(RecvTimeoutError::Disconnected) => {
            state.completed_readers = 2;
        }
    }
    Ok(())
}
