use std::fs::{self, DirEntry};
use std::io;
use std::os::unix::fs::FileTypeExt;
use std::path::Path;

use super::types::DiscoveredPort;

pub(super) fn inspect(
    entry: DirEntry, dev_root: &Path, expected: &str,
) -> io::Result<Option<DiscoveredPort>> {
    let class_entry = entry.file_name().to_string_lossy().into_owned();
    let name = match fs::read_to_string(entry.path().join("name")) {
        Ok(name) => name.trim().to_owned(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    if name != expected {
        return Ok(None);
    }
    let device_path = dev_root.join(&class_entry);
    let metadata = match fs::metadata(&device_path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    if !metadata.file_type().is_char_device() {
        return Ok(None);
    }
    Ok(Some(DiscoveredPort { class_entry, device_path }))
}
