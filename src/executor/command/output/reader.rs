use std::io::{self, Read};
use std::sync::mpsc::Sender;
use std::thread;

use super::Output;

pub(super) fn spawn<R: Read + Send + 'static>(
    mut input: R, name: &'static str, sender: Sender<Output>,
) {
    thread::spawn(move || {
        let mut buffer = [0_u8; 8192];
        loop {
            match input.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => {
                    let bytes = buffer[..count].to_vec();
                    if sender.send(Output::Bytes(name, bytes)).is_err() {
                        return;
                    }
                }
                Err(error)
                    if error.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        let _ = sender.send(Output::Done);
    });
}
