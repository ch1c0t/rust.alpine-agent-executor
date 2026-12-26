use crate::audit::timestamp_ms;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub(super) fn create(root: &Path, id: &str) -> io::Result<PathBuf> {
    for suffix in 0..1000_u16 {
        let name = format!("{id}-{}-{suffix}", timestamp_ms());
        let path = root.join(name);
        match fs::create_dir(&path) {
            Ok(()) => {
                let mode = fs::Permissions::from_mode(0o700);
                fs::set_permissions(&path, mode)?;
                return Ok(path);
            }
            Err(error)
                if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists, "could not allocate run directory",
    ))
}
