use crate::executor::command::process;
use std::io;
use std::process::Child;
use std::time::Instant;

use super::super::state::State;

pub(super) fn check(
    child: &mut Child, state: &mut State,
) -> io::Result<()> {
    if state.status.is_some() {
        return Ok(());
    }
    if let Some(status) = child.try_wait()? {
        state.status = Some(status);
    } else if Instant::now() >= state.deadline {
        state.timed_out = true;
        state.status = Some(process::terminate(child)?);
    }
    Ok(())
}
