use std::io::{self, Write};
use std::time::Duration;

use super::poll;
use super::state;
use super::Port;

impl Port {
    pub fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        let mut offset = 0;
        while offset < bytes.len() {
            let events = poll::wait(
                &self.file, libc::POLLOUT, Duration::from_millis(250),
            )?;
            if state::is_hangup(events) {
                return Err(state::disconnected());
            }
            if events & libc::POLLOUT == 0 {
                continue;
            }
            match self.file.write(&bytes[offset..]) {
                Ok(0) => return Err(state::disconnected()),
                Ok(count) => offset += count,
                Err(error) if state::retry(&error) => {}
                Err(error) if state::is_io_failure(&error) => {
                    return Err(state::disconnected());
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}
