use std::sync::Arc;

use wharf_files::TransferAction;

use crate::{
    BrowseError, ContainerLibrary, CrossNames, ShareKeeper, SpaceRule, Spot, Transfer,
    TransferRequest, TransferWork,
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
        self.check_names()?;
        let transfer = Transfer::plan(&self.origins, &self.target, library, request)?;
        let (largest, bytes) = self.new_bytes(&transfer);
        self.rule.check_file(&self.target, largest)?;
        Ok(TransferWork {
            held: self.rule.hold(&self.target, bytes)?,
            origins: self.origins,
            target: self.target,
            keeper: self.keeper,
            transfer,
        })
    }

    fn check_names(&self) -> Result<(), BrowseError> {
        self.origins
            .iter()
            .try_for_each(|origin| self.target.check_new(CrossNames::last_part(&origin.path)))
    }

    fn new_bytes(&self, transfer: &Transfer) -> (u64, u64) {
        match self.stays_in_vault(transfer.action) {
            true => (0, 0),
            false => (transfer.largest(), transfer.size()),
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
