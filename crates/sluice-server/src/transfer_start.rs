use std::sync::Arc;

use sluice_files::TransferAction;

use crate::{
    BrowseError, ContainerLibrary, ShareKeeper, SpaceRule, Spot, Transfer, TransferRequest,
    TransferWork,
};

pub struct TransferStart {
    pub origins: Vec<Spot>,
    pub target: Spot,
    pub keeper: ShareKeeper,
    pub rule: SpaceRule,
}

impl TransferStart {
    pub fn prepare(
        self,
        library: Arc<ContainerLibrary>,
        request: &TransferRequest,
    ) -> Result<TransferWork, BrowseError> {
        let transfer = Transfer::plan(&self.origins, &self.target, library, request)?;
        let bytes = self.new_bytes(&transfer);
        Ok(TransferWork {
            held: self.rule.hold(&self.target, bytes)?,
            origins: self.origins,
            target: self.target,
            keeper: self.keeper,
            rule: self.rule,
            transfer,
        })
    }

    fn new_bytes(&self, transfer: &Transfer) -> u64 {
        match self.stays_in_vault(transfer.action) {
            true => 0,
            false => transfer.size(),
        }
    }

    fn stays_in_vault(&self, action: TransferAction) -> bool {
        let same = self
            .origins
            .iter()
            .all(|origin| origin.root == self.target.root);
        same && action == TransferAction::Move
    }
}
