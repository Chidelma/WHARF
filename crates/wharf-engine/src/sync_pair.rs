use wharf_core::RecordFile;
use wharf_local::{IgnoreRules, LocalRoot};
use wharf_s3::RemoteStore;

#[derive(Debug, Clone)]
pub struct SyncPair {
    pub local: LocalRoot,
    pub remote: RemoteStore,
    pub rules: IgnoreRules,
    pub record: RecordFile,
}

impl SyncPair {
    pub fn new(
        local: LocalRoot,
        remote: RemoteStore,
        rules: IgnoreRules,
        record: RecordFile,
    ) -> Self {
        Self {
            local,
            remote,
            rules,
            record,
        }
    }
}
