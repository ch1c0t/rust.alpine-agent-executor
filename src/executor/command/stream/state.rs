use std::process::ExitStatus;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use super::super::output::Output;

pub(super) struct State {
    pub receiver: Receiver<Output>,
    pub deadline: Instant,
    pub status: Option<ExitStatus>,
    pub completed_readers: usize,
    pub timed_out: bool,
}

impl State {
    pub fn new(
        receiver: Receiver<Output>, timeout: std::time::Duration,
    ) -> Self {
        Self {
            receiver, deadline: Instant::now() + timeout,
            status: None, completed_readers: 0, timed_out: false,
        }
    }

    pub fn complete(&self) -> bool {
        self.status.is_some() && self.completed_readers == 2
    }
}
