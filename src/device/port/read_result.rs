use std::fs::File;
use std::io::{self, Read};

use super::state;

pub(super) fn read_chunk(
    file: &mut File,
) -> io::Result<Option<Vec<u8>>> {
    let mut buffer = vec![0_u8; 16 * 1024];
    match file.read(&mut buffer) {
        Ok(0) => Err(state::disconnected()),
        Ok(count) => {
            buffer.truncate(count);
            Ok(Some(buffer))
        }
        Err(error) if state::retry(&error) => Ok(None),
        Err(error) if state::is_io_failure(&error) => {
            Err(state::disconnected())
        }
        Err(error) => Err(error),
    }
}
