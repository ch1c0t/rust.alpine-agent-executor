use std::fs;
use std::io;
use std::os::unix::fs::FileTypeExt;
use std::path::Path;

pub(super) fn is_device(path: &Path) -> io::Result<bool> {
    match fs::metadata(path) {
        Ok(metadata) => Ok(metadata.file_type().is_char_device()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(false)
        }
        Err(error) => Err(error),
    }
}
