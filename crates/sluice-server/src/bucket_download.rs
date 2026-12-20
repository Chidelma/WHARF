use std::path::Path;

use sluice_files::{ClashRule, DriveRoot, FileError, FreeName, TransferProgress, TrashBin};
use sluice_s3::{BucketBrowser, RemoteStore};

use crate::{
    BrowseError, Clock, CrossNames, CrossRequest, CrossStep, ObjectWriter, PutDetails,
    RemoteProblem, S3Key,
};

pub struct BucketDownload {
    root: DriveRoot,
    store: RemoteStore,
}

impl BucketDownload {
    const MOST_FILES: usize = 100_000;
    const SEPARATOR: &'static str = "/";

    pub fn new(root: DriveRoot, store: RemoteStore) -> Self {
        Self { root, store }
    }

    pub async fn plan(&self, request: &CrossRequest) -> Result<Vec<CrossStep>, BrowseError> {
        let folder = self.root.folder(&request.folder)?;
        let browser = self.store.browser();
        let mut clashes = Vec::new();
        let mut steps = Vec::new();
        for path in &request.paths {
            let name = CrossNames::last_part(path);
            let base = Self::base_of(&folder, request, name, &mut clashes);
            steps.extend(Self::keys_of(&browser, path, base).await?);
        }
        Self::refuse_clashes(clashes)?;
        steps.iter().try_for_each(Self::check_target)?;
        Ok(steps)
    }

    pub async fn run(
        &self,
        steps: &[CrossStep],
        progress: &TransferProgress,
        make_way: &dyn Fn(&CrossStep) -> Result<(), FileError>,
    ) -> Result<usize, FileError> {
        progress.set_total(steps.iter().map(|step| step.size).sum());
        for step in steps {
            let writer = self.fetch(step, progress).await?;
            make_way(step)?;
            self.trash_old(step)?;
            self.keep(writer)?;
        }
        Ok(steps.len())
    }

    async fn fetch(
        &self,
        step: &CrossStep,
        progress: &TransferProgress,
    ) -> Result<ObjectWriter, FileError> {
        let key = S3Key::parse(&step.target).map_err(|_| FileError::BadPath)?;
        let mut writer = ObjectWriter::open(&self.root, &key).map_err(Self::failed)?;
        let opened = self.store.browser().open(&step.source, None).await;
        let mut body = opened
            .map_err(|error| FileError::Io(RemoteProblem::sentence(&error)))?
            .body;
        loop {
            let chunk = body.try_next().await;
            let bytes = match (progress.is_cancelled(), chunk) {
                (true, _) => return Self::stop(writer, FileError::Cancelled),
                (false, Err(error)) => return Self::stop(writer, FileError::Io(error.to_string())),
                (false, Ok(None)) => break,
                (false, Ok(Some(bytes))) => bytes,
            };
            writer.write(&bytes).map_err(Self::failed)?;
            progress.add_done(bytes.len() as u64);
        }
        Ok(writer)
    }

    fn trash_old(&self, step: &CrossStep) -> Result<(), FileError> {
        let old = self.root.item(&step.target).ok();
        old.filter(|item| item.full().is_file())
            .map_or(Ok(()), |item| {
                let kept = TrashBin::open(&self.root).put(&item, Clock::now_seconds());
                kept.map(|_| ())
            })
    }

    fn keep(&self, writer: ObjectWriter) -> Result<(), FileError> {
        let placed = writer.finish(&self.root, &PutDetails::default());
        placed.map(|_| ()).map_err(Self::failed)
    }

    fn stop(writer: ObjectWriter, error: FileError) -> Result<ObjectWriter, FileError> {
        writer.cancel();
        Err(error)
    }

    fn base_of(
        folder: &Path,
        request: &CrossRequest,
        name: &str,
        clashes: &mut Vec<String>,
    ) -> Option<String> {
        let taken = folder.join(name).symlink_metadata().is_ok();
        match (taken, request.clash) {
            (false, _) | (true, ClashRule::Replace) => {
                Some(CrossNames::join(&request.folder, name))
            }
            (true, ClashRule::Skip) => None,
            (true, ClashRule::KeepBoth) => Some(CrossNames::join(
                &request.folder,
                &FreeName::in_folder(folder, name),
            )),
            (true, ClashRule::Ask) => {
                clashes.push(name.to_string());
                None
            }
        }
    }

    async fn keys_of(
        browser: &BucketBrowser,
        path: &str,
        base: Option<String>,
    ) -> Result<Vec<CrossStep>, BrowseError> {
        let Some(base) = base else {
            return Ok(Vec::new());
        };
        let size = browser.size_of(path).await.map_err(Self::remote)?;
        match size {
            Some(size) => Ok(vec![CrossStep {
                source: path.to_string(),
                target: base,
                size,
            }]),
            None => Self::folder_keys(browser, path, &base).await,
        }
    }

    async fn folder_keys(
        browser: &BucketBrowser,
        path: &str,
        base: &str,
    ) -> Result<Vec<CrossStep>, BrowseError> {
        let files = browser
            .files_under(path, Self::MOST_FILES)
            .await
            .map_err(Self::remote)?;
        let prefix = format!(
            "{}{}",
            path.trim_end_matches(Self::SEPARATOR),
            Self::SEPARATOR
        );
        let steps: Vec<CrossStep> = files
            .into_iter()
            .filter_map(|file| {
                let rest = file.key.strip_prefix(&prefix)?.to_string();
                Some(CrossStep {
                    source: file.key,
                    target: CrossNames::join(base, &rest),
                    size: file.size,
                })
            })
            .collect();
        Self::found(steps)
    }

    fn found(steps: Vec<CrossStep>) -> Result<Vec<CrossStep>, BrowseError> {
        match steps.is_empty() {
            true => Err(BrowseError::NotFound),
            false => Ok(steps),
        }
    }

    fn check_target(step: &CrossStep) -> Result<(), BrowseError> {
        S3Key::parse(&step.target)
            .map(|_| ())
            .map_err(|_| BrowseError::BadPath)
    }

    fn refuse_clashes(clashes: Vec<String>) -> Result<(), BrowseError> {
        match clashes.is_empty() {
            true => Ok(()),
            false => Err(BrowseError::Clash(clashes)),
        }
    }

    fn failed(error: crate::S3Error) -> FileError {
        FileError::Io(error.to_string())
    }

    fn remote(error: sluice_s3::RemoteError) -> BrowseError {
        BrowseError::Remote(RemoteProblem::sentence(&error))
    }
}
