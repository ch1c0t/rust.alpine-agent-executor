mod char_device;
mod name;

use std::fs::DirEntry;
use std::io;
use std::path::Path;

use super::types::DiscoveredPort;

pub(super) fn inspect(
    entry: DirEntry, dev_root: &Path, expected: &str,
) -> io::Result<Option<DiscoveredPort>> {
    let class_entry = entry.file_name().to_string_lossy().into_owned();
    let Some(name) = name::read(&entry.path().join("name"))? else {
        return Ok(None);
    };
    if name != expected {
        return Ok(None);
    }
    let device_path = dev_root.join(&class_entry);
    if !char_device::is_device(&device_path)? {
        return Ok(None);
    }
    Ok(Some(DiscoveredPort { class_entry, device_path }))
}
