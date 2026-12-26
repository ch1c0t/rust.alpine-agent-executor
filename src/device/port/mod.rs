mod open;
mod poll;
mod read;
mod read_result;
mod state;
mod write;

use std::fs::File;

pub struct Port {
    pub(super) file: File,
}
