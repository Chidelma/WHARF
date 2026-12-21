use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Default)]
pub struct RefusalBook {
    last: Mutex<BTreeMap<String, (IpAddr, u64)>>,
}

impl RefusalBook {
    pub fn note(&self, app: &str, address: IpAddr, at: u64) {
        self.locked().insert(app.to_string(), (address, at));
    }

    pub fn last(&self, app: &str) -> Option<(IpAddr, u64)> {
        self.locked().get(app).copied()
    }

    pub fn forget(&self, app: &str) {
        self.locked().remove(app);
    }

    fn locked(&self) -> MutexGuard<'_, BTreeMap<String, (IpAddr, u64)>> {
        self.last.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
