use std::io;
use std::time::Duration;

use super::{poll, Port};

pub(super) fn is_hangup(events: i16) -> bool {
    events & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0
}

pub(super) fn disconnected() -> io::Error {
    io::Error::new(
        io::ErrorKind::NotConnected,
        "virtio-serial device disconnected",
    )
}

pub(super) fn retry(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::WouldBlock
        || error.kind() == io::ErrorKind::Interrupted
}

pub(super) fn is_io_failure(error: &io::Error) -> bool {
    error.raw_os_error() == Some(libc::EIO)
}

impl Port {
    pub fn is_disconnected(&self) -> io::Result<bool> {
        let events = poll::wait(&self.file, 0, Duration::ZERO)?;
        Ok(is_hangup(events))
    }
}
