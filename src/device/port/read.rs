use std::io;
use std::time::Duration;

use super::poll;
use super::state;
use super::Port;

impl Port {
    pub fn read_available(
        &mut self, timeout: Duration,
    ) -> io::Result<Option<Vec<u8>>> {
        let events = poll::wait(&self.file, libc::POLLIN, timeout)?;
        if events & libc::POLLIN == 0 {
            return no_input(events);
        }
        super::read_result::read_chunk(&mut self.file)
    }
}

fn no_input(events: i16) -> io::Result<Option<Vec<u8>>> {
    if state::is_hangup(events) {
        return Err(state::disconnected());
    }
    Ok(None)
}
