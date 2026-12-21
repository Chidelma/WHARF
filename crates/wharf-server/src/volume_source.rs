use std::sync::Arc;

use wharf_volumes::{Volume, VolumeList};

#[derive(Clone)]
pub struct VolumeSource {
    read: Arc<dyn Fn() -> Vec<Volume> + Send + Sync>,
}

impl VolumeSource {
    pub fn system() -> Self {
        Self {
            read: Arc::new(VolumeList::read),
        }
    }

    pub fn fixed(volumes: Vec<Volume>) -> Self {
        Self {
            read: Arc::new(move || volumes.clone()),
        }
    }

    pub fn read(&self) -> Vec<Volume> {
        (self.read)()
    }
}
