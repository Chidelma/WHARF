use std::sync::Arc;

use sluice_files::{CopySource, DriveRoot, TransferAction, TransferPlan};

use crate::{BrowseError, ContainerLibrary, Spot, TransferRequest, TransferSources};

pub struct Transfer {
    pub action: TransferAction,
    pub plan: TransferPlan,
    pub source: Box<dyn CopySource>,
}

impl Transfer {
    pub fn plan(
        origins: &[Spot],
        target: &Spot,
        library: Arc<ContainerLibrary>,
        request: &TransferRequest,
    ) -> Result<Self, BrowseError> {
        let sources = TransferSources::find(origins, library, request.action)?;
        let folder = DriveRoot::open(&target.root)?.folder(&target.path)?;
        Ok(Self {
            action: request.action,
            plan: TransferPlan::make(sources.items, folder, request.clash)?,
            source: sources.reader,
        })
    }

    pub fn largest(&self) -> u64 {
        let sources = self.plan.steps.iter().map(|step| step.source.full());
        let sizes = sources.map(|source| self.source.largest_of(&source));
        sizes.max().unwrap_or_default()
    }

    pub fn size(&self) -> u64 {
        let sources = self.plan.steps.iter().map(|step| step.source.full());
        sources.map(|source| self.source.size_of(&source)).sum()
    }
}
