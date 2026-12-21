use std::sync::Arc;

use tokio::sync::watch;

#[derive(Clone)]
pub struct StopSignal {
    sender: Arc<watch::Sender<bool>>,
    receiver: watch::Receiver<bool>,
}

impl StopSignal {
    pub fn new() -> Self {
        let (sender, receiver) = watch::channel(false);
        Self {
            sender: Arc::new(sender),
            receiver,
        }
    }

    pub fn stop(&self) {
        self.sender.send_replace(true);
    }

    pub async fn wait(mut self) {
        let _stopped = self.receiver.wait_for(|stopped| *stopped).await.is_ok();
    }
}

impl Default for StopSignal {
    fn default() -> Self {
        Self::new()
    }
}
