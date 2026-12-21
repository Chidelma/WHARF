use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::runtime::{Builder, Runtime};
use tokio::sync::mpsc;
use wharf_core::RecordFile;
use wharf_engine::SyncPair;
use wharf_local::{IgnoreRules, LocalRoot};
use wharf_s3::{AwsFiles, BucketState, RemoteSettings, RemoteStore};

use crate::folder_watch::FolderWatch;
use crate::pair_book::PairBook;
use crate::pair_command::PairCommand;
use crate::pair_handle::PairHandle;
use crate::pair_worker::PairWorker;
use crate::status_board::StatusBoard;
use crate::{
    BucketClaim, DriveId, DriveMarker, DriveRule, EmptyDrive, PairId, PairSettings, PairSetup,
    PairState, PairStatus, RestoreMark, ServiceError, SettingsFile, VolumeId,
};

pub struct SyncService {
    runtime: Runtime,
    data_folder: PathBuf,
    aws: AwsFiles,
    drives: Arc<dyn DriveRule>,
    board: StatusBoard,
    book: PairBook,
    handles: Mutex<BTreeMap<String, PairHandle>>,
}

impl SyncService {
    const PAIRS_FOLDER: &'static str = "pairs";
    const RECORD_FILE: &'static str = "sync-record.jsonl";
    const SECONDS_PER_MINUTE: u64 = 60;
    const SHUTDOWN_WAIT: Duration = Duration::from_secs(5);
    const NO_WATCH: &'static str =
        "Wharf cannot watch this drive for changes, so it checks it on a timer instead";
    const WHOLE_BUCKET: &'static str = "";
    const VERBATIM_PREFIX: &'static str = r"\\?\";
    const WEB_NAMES: [&'static str; 2] = [".wharf-trash", ".wharf"];
    const WEB_UPLOAD_ENDING: &'static str = ".wharf-upload";

    pub fn open(
        data_folder: &Path,
        aws: AwsFiles,
        drives: Arc<dyn DriveRule>,
    ) -> Result<Self, ServiceError> {
        let runtime = Builder::new_multi_thread().enable_all().build()?;
        let file = SettingsFile::in_folder(data_folder);
        let pairs = file.load()?;
        let service = Self {
            runtime,
            data_folder: data_folder.to_path_buf(),
            aws,
            drives,
            board: StatusBoard::default(),
            book: PairBook::new(pairs.clone(), file),
            handles: Mutex::new(BTreeMap::new()),
        };
        service.start_all(&pairs);
        Ok(service)
    }

    pub fn statuses(&self) -> Vec<PairStatus> {
        self.board.all()
    }

    pub fn settings(&self) -> Vec<PairSettings> {
        self.lock_pairs().clone()
    }

    pub fn test_connection(&self, setup: &PairSetup) -> Result<BucketState, ServiceError> {
        self.checked_drive(&setup.drive)?;
        let store = self.store_for(setup)?;
        Ok(self.runtime.block_on(store.bucket_state())?)
    }

    pub fn add_pair(&self, setup: &PairSetup) -> Result<String, ServiceError> {
        let bucket = self.test_connection(setup)?;
        let drive = self.checked_drive(&setup.drive)?;
        let mut pairs = self.lock_pairs();
        Self::check_overlap(&pairs, &drive, &self.data_folder)?;
        Self::check_bucket_free(&pairs, setup)?;
        let id = PairId::next(&Self::ids(&pairs));
        let drive_id = DriveMarker::read(&drive).unwrap_or_else(DriveId::new_text);
        Self::mark_drive(&drive, &drive_id)?;
        self.claim_bucket(setup, &drive_id, bucket)?;
        let mut settings = PairSettings::from_setup(&id, setup);
        settings.drive = drive;
        settings.drive_id = drive_id;
        settings.volume_id = VolumeId::of(&settings.drive);
        pairs.push(settings.clone());
        self.save_settings(&pairs)?;
        drop(pairs);
        self.start(&settings);
        Ok(id)
    }

    pub fn remove_pair(&self, id: &str) -> Result<(), ServiceError> {
        let mut pairs = self.lock_pairs();
        let position = Self::position(&pairs, id)?;
        pairs.remove(position);
        self.save_settings(&pairs)?;
        drop(pairs);
        self.lock_handles().remove(id);
        self.board.remove(id);
        Self::remove_folder(&self.pair_folder(id));
        Ok(())
    }

    pub fn restore_pair(&self, id: &str, drive_text: &str) -> Result<(), ServiceError> {
        let drive = self.checked_drive(drive_text)?;
        let others = self.other_pairs(id)?;
        Self::check_overlap(&others, &drive, &self.data_folder)?;
        EmptyDrive::check(&drive, id)?;
        RestoreMark::new(&drive, id)
            .write()
            .map_err(|_| ServiceError::ReadOnlyDrive(drive.display().to_string()))?;
        self.send(id, PairCommand::Restore(drive, DriveId::new_text()))
    }

    pub fn sync_now(&self, id: &str) -> Result<(), ServiceError> {
        self.send(id, PairCommand::SyncNow)
    }

    pub fn allow_deletes(&self, id: &str) -> Result<(), ServiceError> {
        self.send(id, PairCommand::AllowDeletes)
    }

    pub fn use_drive(&self, id: &str) -> Result<(), ServiceError> {
        self.send(id, PairCommand::UseDrive)
    }

    pub fn set_paused(&self, id: &str, paused: bool) -> Result<(), ServiceError> {
        let mut pairs = self.lock_pairs();
        let position = Self::position(&pairs, id)?;
        pairs[position].paused = paused;
        self.save_settings(&pairs)?;
        drop(pairs);
        let handles = self.lock_handles();
        let handle = handles
            .get(id)
            .ok_or_else(|| ServiceError::UnknownPair(id.to_string()))?;
        handle.set_paused(paused);
        Ok(())
    }

    pub fn shutdown(self) {
        self.lock_handles().clear();
        self.runtime.shutdown_timeout(Self::SHUTDOWN_WAIT);
    }

    fn start_all(&self, pairs: &[PairSettings]) {
        for settings in pairs {
            self.start(settings);
        }
    }

    fn start(&self, settings: &PairSettings) {
        self.board.insert(PairStatus::starting(settings));
        let handle = self.spawn_worker(settings);
        self.lock_handles().insert(settings.id.clone(), handle);
    }

    fn spawn_worker(&self, settings: &PairSettings) -> PairHandle {
        let (command_sender, commands) = mpsc::unbounded_channel();
        let (change_sender, changes) = mpsc::unbounded_channel();
        let paused = Arc::new(AtomicBool::new(settings.paused));
        let watch = self.watch(settings, change_sender.clone());
        let built = self.build_pair(settings);
        let worker = built.map(|pair| PairWorker {
            id: settings.id.clone(),
            pair,
            board: self.board.clone(),
            paused: paused.clone(),
            commands,
            changes,
            change_sender,
            watch,
            check_every: Duration::from_secs(
                u64::from(settings.check_minutes) * Self::SECONDS_PER_MINUTE,
            ),
            finder: settings.finder(),
            claim: settings.claim(),
            book: self.book.clone(),
        });
        self.launch(&settings.id, worker);
        PairHandle::new(command_sender, paused)
    }

    fn launch(&self, id: &str, worker: Result<PairWorker, ServiceError>) {
        match worker {
            Ok(worker) => drop(self.runtime.spawn(worker.run())),
            Err(error) => self
                .board
                .set_state(id, PairState::Failed(error.to_string())),
        }
    }

    fn watch(
        &self,
        settings: &PairSettings,
        changes: mpsc::UnboundedSender<()>,
    ) -> Option<FolderWatch> {
        let watch = FolderWatch::start(&settings.drive, changes).ok();
        let connected = settings.marker().present();
        self.note_missing_watch(&settings.id, Self::lost_watch(watch.is_some(), connected));
        watch
    }

    fn lost_watch(watching: bool, connected: bool) -> bool {
        if watching {
            return false;
        }
        connected
    }

    fn note_missing_watch(&self, id: &str, missing: bool) {
        if missing {
            self.board.add_problem(id, Self::NO_WATCH.to_string());
        }
    }

    fn build_pair(&self, settings: &PairSettings) -> Result<SyncPair, ServiceError> {
        self.check_profile(&settings.profile)?;
        let remote = RemoteStore::connect_profile(
            &settings.remote_settings()?,
            &self.aws,
            &settings.profile,
        );
        let record = RecordFile::new(self.pair_folder(&settings.id).join(Self::RECORD_FILE));
        Ok(SyncPair::new(
            LocalRoot::new(&settings.drive),
            remote,
            Self::rules(settings),
            record,
        ))
    }

    fn rules(settings: &PairSettings) -> IgnoreRules {
        let mut rules = IgnoreRules::default();
        rules.add_name(DriveMarker::FILE_NAME);
        rules.add_name(RestoreMark::FILE_NAME);
        Self::WEB_NAMES.iter().for_each(|name| rules.add_name(name));
        rules.add_suffix(Self::WEB_UPLOAD_ENDING);
        for name in &settings.extra_ignored {
            rules.add_name(name);
        }
        rules
    }

    fn send(&self, id: &str, command: PairCommand) -> Result<(), ServiceError> {
        let handles = self.lock_handles();
        let handle = handles
            .get(id)
            .ok_or_else(|| ServiceError::UnknownPair(id.to_string()))?;
        handle.send(command);
        Ok(())
    }

    fn checked_drive(&self, text: &str) -> Result<PathBuf, ServiceError> {
        let drive = Self::canonical(text)?;
        self.drives.check(&drive)?;
        Ok(drive)
    }

    fn canonical(text: &str) -> Result<PathBuf, ServiceError> {
        let drive =
            fs::canonicalize(text).map_err(|_| ServiceError::MissingDrive(text.to_string()))?;
        Self::check_folder(&drive)?;
        Ok(PathBuf::from(
            drive
                .display()
                .to_string()
                .trim_start_matches(Self::VERBATIM_PREFIX),
        ))
    }

    fn check_folder(folder: &Path) -> Result<(), ServiceError> {
        match folder.is_dir() {
            true => Ok(()),
            false => Err(ServiceError::MissingDrive(folder.display().to_string())),
        }
    }

    fn check_bucket_free(pairs: &[PairSettings], setup: &PairSetup) -> Result<(), ServiceError> {
        let taken = pairs
            .iter()
            .any(|pair| pair.same_bucket(&setup.endpoint, &setup.bucket));
        match taken {
            true => Err(ServiceError::BucketInUse(setup.bucket.clone())),
            false => Ok(()),
        }
    }

    fn check_profile(&self, profile: &str) -> Result<(), ServiceError> {
        match self.aws.has_profile(profile) {
            true => Ok(()),
            false => Err(ServiceError::MissingProfile(profile.to_string())),
        }
    }

    fn store_for(&self, setup: &PairSetup) -> Result<RemoteStore, ServiceError> {
        self.check_profile(&setup.profile)?;
        let settings = RemoteSettings::new(
            &setup.endpoint,
            &setup.region,
            &setup.bucket,
            Self::WHOLE_BUCKET,
        )?;
        Ok(RemoteStore::connect_profile(
            &settings,
            &self.aws,
            &setup.profile,
        ))
    }

    fn claim_bucket(
        &self,
        setup: &PairSetup,
        drive_id: &str,
        bucket: BucketState,
    ) -> Result<(), ServiceError> {
        let store = self.store_for(setup)?;
        let claim = BucketClaim::new(drive_id, &setup.bucket);
        self.runtime
            .block_on(Self::create_and_claim(&store, &claim, bucket))
    }

    async fn create_and_claim(
        store: &RemoteStore,
        claim: &BucketClaim,
        bucket: BucketState,
    ) -> Result<(), ServiceError> {
        Self::create_when_missing(store, bucket).await?;
        claim.take(store).await
    }

    async fn create_when_missing(
        store: &RemoteStore,
        bucket: BucketState,
    ) -> Result<(), ServiceError> {
        match bucket {
            BucketState::Ready => Ok(()),
            BucketState::Missing => Ok(store.create_bucket().await?),
        }
    }

    fn mark_drive(drive: &Path, id: &str) -> Result<(), ServiceError> {
        DriveMarker::new(drive, id)
            .write()
            .map_err(|_| ServiceError::ReadOnlyDrive(drive.display().to_string()))
    }

    fn check_overlap(
        pairs: &[PairSettings],
        folder: &Path,
        data_folder: &Path,
    ) -> Result<(), ServiceError> {
        let overlapping =
            pairs.iter().any(|pair| pair.overlaps(folder)) || Self::nested(folder, data_folder);
        match overlapping {
            true => Err(ServiceError::DriveInUse(folder.display().to_string())),
            false => Ok(()),
        }
    }

    fn nested(folder: &Path, data_folder: &Path) -> bool {
        let data_folder =
            fs::canonicalize(data_folder).unwrap_or_else(|_| data_folder.to_path_buf());
        folder.starts_with(&data_folder) || data_folder.starts_with(folder)
    }

    fn position(pairs: &[PairSettings], id: &str) -> Result<usize, ServiceError> {
        pairs
            .iter()
            .position(|pair| pair.id == id)
            .ok_or_else(|| ServiceError::UnknownPair(id.to_string()))
    }

    fn ids(pairs: &[PairSettings]) -> BTreeSet<String> {
        pairs.iter().map(|pair| pair.id.clone()).collect()
    }

    fn save_settings(&self, pairs: &[PairSettings]) -> Result<(), ServiceError> {
        self.book.save(pairs)
    }

    fn other_pairs(&self, id: &str) -> Result<Vec<PairSettings>, ServiceError> {
        let pairs = self.lock_pairs();
        Self::position(&pairs, id)?;
        Ok(pairs.iter().filter(|pair| pair.id != id).cloned().collect())
    }

    fn pair_folder(&self, id: &str) -> PathBuf {
        self.data_folder.join(Self::PAIRS_FOLDER).join(id)
    }

    fn remove_folder(folder: &Path) {
        let removed = fs::remove_dir_all(folder);
        drop(removed);
    }

    fn lock_pairs(&self) -> MutexGuard<'_, Vec<PairSettings>> {
        self.book.lock()
    }

    fn lock_handles(&self) -> MutexGuard<'_, BTreeMap<String, PairHandle>> {
        self.handles
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
