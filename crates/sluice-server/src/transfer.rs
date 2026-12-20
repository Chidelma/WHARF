use std::sync::Arc;

use sluice_files::{CopySource, DriveRoot, TransferAction, TransferPlan};

use crate::{BrowseError, ContainerLibrary, TransferRequest, TransferSources};

pub struct Transfer {
    pub action: TransferAction,
    pub plan: TransferPlan,
    pub source: Box<dyn CopySource>,
}

impl Transfer {
    pub fn plan(
        origin: &DriveRoot,
        root: &DriveRoot,
        library: Arc<ContainerLibrary>,
        request: &TransferRequest,
    ) -> Result<Self, BrowseError> {
        let sources = TransferSources::find(origin, library, request)?;
        let folder = root.folder(&request.to)?;
        Ok(Self {
            action: request.action,
            plan: TransferPlan::make(sources.items, folder, request.clash)?,
            source: sources.reader,
        })
    }
}
