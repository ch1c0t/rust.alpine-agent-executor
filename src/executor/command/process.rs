use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, ExitStatus};

pub struct ProcessResult {
    pub exit_code: i32,
    pub timed_out: bool,
    pub pid: u32,
}

pub(super) fn terminate(child: &mut Child) -> io::Result<ExitStatus> {
    let group = -(child.id() as i32);
    unsafe { libc::kill(group, libc::SIGKILL); }
    let _ = child.kill();
    child.wait()
}

pub(super) fn code(status: ExitStatus) -> i32 {
    status.code()
        .or_else(|| status.signal().map(|signal| 128 + signal))
        .unwrap_or(1)
}
