use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::sync::mpsc::UnboundedSender;

use crate::pair_command::PairCommand;

pub struct PairHandle {
    commands: UnboundedSender<PairCommand>,
    paused: Arc<AtomicBool>,
}

impl PairHandle {
    pub fn new(commands: UnboundedSender<PairCommand>, paused: Arc<AtomicBool>) -> Self {
        Self { commands, paused }
    }

    pub fn send(&self, command: PairCommand) {
        self.commands.send(command).ok();
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
        self.send(PairCommand::SyncNow);
    }
}

impl Drop for PairHandle {
    fn drop(&mut self) {
        self.send(PairCommand::Stop);
    }
}
