use std::fs;
use std::io;
use std::path::Path;

use super::entry;
use super::types::DiscoveredPort;

pub fn discover_port(
    sysfs: &Path, dev: &Path, expected: &str,
) -> io::Result<Option<DiscoveredPort>> {
    let entries = match fs::read_dir(sysfs) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    let mut entries = entries.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|item| item.file_name());
    for item in entries {
        if let Some(port) = entry::inspect(item, dev, expected)? {
            return Ok(Some(port));
        }
    }
    Ok(None)
}
