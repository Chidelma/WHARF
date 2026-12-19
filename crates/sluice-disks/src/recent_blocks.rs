use std::sync::Arc;

pub struct RecentBlocks {
    most: usize,
    blocks: Vec<(u64, Arc<Vec<u8>>)>,
}

impl RecentBlocks {
    pub fn new(most: usize) -> Self {
        Self {
            most,
            blocks: Vec::new(),
        }
    }

    pub fn find(&mut self, key: u64) -> Option<Arc<Vec<u8>>> {
        let position = self.blocks.iter().position(|(held, _)| *held == key)?;
        let found = self.blocks.remove(position);
        let bytes = Arc::clone(&found.1);
        self.blocks.push(found);
        Some(bytes)
    }

    pub fn keep(&mut self, key: u64, bytes: Vec<u8>) -> Arc<Vec<u8>> {
        let bytes = Arc::new(bytes);
        self.blocks.push((key, Arc::clone(&bytes)));
        let extra = self.blocks.len().saturating_sub(self.most);
        self.blocks.drain(..extra);
        bytes
    }
}
