use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::time::Duration;

pub(super) fn wait(
    file: &File, requested: i16, timeout: Duration,
) -> io::Result<i16> {
    let mut descriptor = libc::pollfd {
        fd: file.as_raw_fd(),
        events: requested,
        revents: 0,
    };
    let millis = timeout.as_millis().min(i32::MAX as u128) as i32;
    let result = unsafe { libc::poll(&mut descriptor, 1, millis) };
    if result < 0 {
        let error = io::Error::last_os_error();
        if error.kind() == io::ErrorKind::Interrupted {
            return Ok(0);
        }
        return Err(error);
    }
    Ok(descriptor.revents)
}
