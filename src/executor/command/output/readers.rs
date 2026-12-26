use std::process::Child;
use std::sync::mpsc::{self, Receiver};

use super::reader;
use super::Output;

pub(super) fn start(child: &mut Child) -> Receiver<Output> {
    let (sender, receiver) = mpsc::channel();
    let stdout = child.stdout.take().expect("stdout pipe configured");
    let stderr = child.stderr.take().expect("stderr pipe configured");
    reader::spawn(stdout, "stdout", sender.clone());
    reader::spawn(stderr, "stderr", sender);
    receiver
}
