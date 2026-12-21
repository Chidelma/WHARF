use std::path::{Path, PathBuf};

use wharf_files::{ClashRule, DriveRoot, FileError, FreeName, TransferProgress};
use wharf_s3::{BucketBrowser, RemoteStore};

use crate::{
    BlockingWork, BrowseError, CrossNames, CrossRequest, CrossStep, DriveWalk, RemoteProblem,
};

pub struct BucketUpload {
    root: PathBuf,
    store: RemoteStore,
}

impl BucketUpload {
    pub fn new(root: PathBuf, store: RemoteStore) -> Self {
        Self { root, store }
    }

    pub async fn plan(&self, request: &CrossRequest) -> Result<Vec<CrossStep>, BrowseError> {
        let browser = self.store.browser();
        let mut clashes = Vec::new();
        let mut steps = Vec::new();
        for path in &request.paths {
            let name = CrossNames::last_part(path);
            let base = Self::base_of(&browser, request, name, &mut clashes).await?;
            steps.extend(self.walk(path, base).await?);
        }
        Self::refuse_clashes(clashes)?;
        Ok(steps)
    }

    pub async fn run(
        &self,
        steps: &[CrossStep],
        progress: &TransferProgress,
    ) -> Result<usize, FileError> {
        progress.set_total(steps.iter().map(|step| step.size).sum());
        for step in steps {
            Self::check_going(progress)?;
            let sent = self
                .store
                .upload_key(&step.target, Path::new(&step.source))
                .await;
            sent.map_err(|error| FileError::Io(RemoteProblem::sentence(&error)))?;
            progress.add_done(step.size);
        }
        Ok(steps.len())
    }

    async fn walk(&self, path: &str, base: Option<String>) -> Result<Vec<CrossStep>, BrowseError> {
        let Some(base) = base else {
            return Ok(Vec::new());
        };
        let root = self.root.clone();
        let path = path.to_string();
        BlockingWork::run(move || Self::walk_now(&root, &path, &base)).await
    }

    fn walk_now(root: &Path, path: &str, base: &str) -> Result<Vec<CrossStep>, BrowseError> {
        let item = DriveRoot::open(root)?.item(path)?;
        DriveWalk::steps(&item.full(), base)
    }

    async fn base_of(
        browser: &BucketBrowser,
        request: &CrossRequest,
        name: &str,
        clashes: &mut Vec<String>,
    ) -> Result<Option<String>, BrowseError> {
        let key = CrossNames::join(&request.folder, name);
        let taken = Self::taken(browser, &key).await?;
        match (taken, request.clash) {
            (false, _) | (true, ClashRule::Replace) => Ok(Some(key)),
            (true, ClashRule::Skip) => Ok(None),
            (true, ClashRule::KeepBoth) => {
                Ok(Some(Self::free_key(browser, &request.folder, name).await?))
            }
            (true, ClashRule::Ask) => {
                clashes.push(name.to_string());
                Ok(None)
            }
        }
    }

    async fn free_key(
        browser: &BucketBrowser,
        folder: &str,
        name: &str,
    ) -> Result<String, BrowseError> {
        for candidate in FreeName::candidates(name) {
            let key = CrossNames::join(folder, &candidate);
            if !Self::taken(browser, &key).await? {
                return Ok(key);
            }
        }
        Err(BrowseError::BadName)
    }

    async fn taken(browser: &BucketBrowser, key: &str) -> Result<bool, BrowseError> {
        let file = browser.size_of(key).await.map_err(Self::remote)?;
        let folder = browser.has_folder(key).await.map_err(Self::remote)?;
        Ok(file.is_some() || folder)
    }

    fn refuse_clashes(clashes: Vec<String>) -> Result<(), BrowseError> {
        match clashes.is_empty() {
            true => Ok(()),
            false => Err(BrowseError::Clash(clashes)),
        }
    }

    fn check_going(progress: &TransferProgress) -> Result<(), FileError> {
        match progress.is_cancelled() {
            true => Err(FileError::Cancelled),
            false => Ok(()),
        }
    }

    fn remote(error: wharf_s3::RemoteError) -> BrowseError {
        BrowseError::Remote(RemoteProblem::sentence(&error))
    }
}
