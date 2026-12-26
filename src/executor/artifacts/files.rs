use serde_json::Value;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

pub(super) fn create_output(path: &Path) -> io::Result<File> {
    OpenOptions::new().create_new(true).write(true)
        .mode(0o600).custom_flags(libc::O_CLOEXEC | libc::O_NOFOLLOW)
        .open(path)
}

pub fn write_json(path: &Path, value: &Value) -> io::Result<()> {
    let mut file = create_output(path)?;
    serde_json::to_writer_pretty(&mut file, value)
        .map_err(io::Error::other)?;
    file.write_all(b"\n")?;
    file.sync_all()
}
