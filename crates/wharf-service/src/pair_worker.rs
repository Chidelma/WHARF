use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use wharf_engine::{PassOptions, PassReport, RestorePass, SyncPair, SyncPass};
use wharf_local::LocalRoot;

use crate::folder_watch::FolderWatch;
use crate::pair_book::PairBook;
use crate::pair_command::PairCommand;
use crate::status_board::StatusBoard;
use crate::wake::Wake;
use crate::{
    BucketClaim, DriveFinder, DriveMarker, DrivePlaceSaved, DriveSearch, PairState, RestoreMark,
    ServiceError,
};

pub struct PairWorker {
    pub id: String,
    pub pair: SyncPair,
    pub board: StatusBoard,
    pub paused: Arc<AtomicBool>,
    pub commands: UnboundedReceiver<PairCommand>,
    pub changes: UnboundedReceiver<()>,
    pub change_sender: UnboundedSender<()>,
    pub watch: Option<FolderWatch>,
    pub check_every: Duration,
    pub finder: DriveFinder,
    pub claim: BucketClaim,
    pub book: PairBook,
}

impl PairWorker {
    const QUIET: Duration = Duration::from_secs(2);
    const DRIVE_CHECK: Duration = Duration::from_secs(15);

    pub async fn run(mut self) {
        let mut wake = Wake::Sync(false);
        while wake != Wake::Stop {
            self.handle(wake).await;
            wake = self.next_wake().await;
        }
    }

    async fn handle(&mut self, wake: Wake) {
        match wake {
            Wake::Sync(allow_deletes) => self.sync_unless_paused(allow_deletes).await,
            Wake::Restore(drive, drive_id) => self.restore(&drive, &drive_id).await,
            Wake::UseDrive => self.use_drive().await,
            Wake::Stop => {}
        }
    }

    async fn restore(&mut self, drive: &Path, drive_id: &str) {
        let result = self.copy_and_switch(drive, drive_id).await;
        self.after_restore(result);
    }

    async fn copy_and_switch(
        &mut self,
        drive: &Path,
        drive_id: &str,
    ) -> Result<PassReport, ServiceError> {
        let mut target = self.pair.clone();
        target.local = LocalRoot::new(drive);
        let report = RestorePass::run(&target, &PassOptions::default(), &|done, total| {
            self.board
                .set_state(&self.id, PairState::Restoring { done, total })
        })
        .await?;
        Self::check_complete(&report)?;
        self.take_over(drive, drive_id).await?;
        Ok(report)
    }

    fn check_complete(report: &PassReport) -> Result<(), ServiceError> {
        match report.failed.first() {
            Some((path, problem)) => Err(ServiceError::RestoreIncomplete(
                report.failed.len(),
                format!("{path}: {problem}"),
            )),
            None => Ok(()),
        }
    }

    async fn take_over(&mut self, drive: &Path, drive_id: &str) -> Result<(), ServiceError> {
        DriveMarker::new(drive, drive_id)
            .write()
            .map_err(|_| ServiceError::ReadOnlyDrive(drive.display().to_string()))?;
        let claim = self.claim.for_drive(drive_id);
        claim.write(&self.pair.remote).await?;
        let volume = self.finder.volume_of(drive);
        let place = DrivePlaceSaved::new(drive, drive_id, volume.as_deref());
        self.book.switch_drive(&self.id, &place)?;
        RestoreMark::new(drive, &self.id).remove();
        self.claim = claim;
        self.finder = DriveFinder::new(drive, drive_id, volume.as_deref());
        self.follow(drive);
        Ok(())
    }

    async fn use_drive(&mut self) {
        let search = self.finder.find();
        self.mark_unmarked(&search);
        self.sync_unless_paused(false).await;
    }

    fn mark_unmarked(&self, search: &DriveSearch) {
        if let DriveSearch::Unmarked(place) = search {
            self.write_mark(place);
        }
    }

    fn write_mark(&self, place: &Path) {
        let written = DriveMarker::new(place, self.finder.drive_id()).write();
        written.err().into_iter().for_each(|_| {
            let problem = ServiceError::ReadOnlyDrive(place.display().to_string());
            self.board.add_problem(&self.id, problem.to_string());
        });
    }

    fn after_restore(&self, result: Result<PassReport, ServiceError>) {
        match result {
            Ok(report) => self.board.finish(&self.id, Ok(report), Self::now_millis()),
            Err(error) => self
                .board
                .set_state(&self.id, PairState::Failed(error.to_string())),
        }
    }

    async fn next_wake(&mut self) -> Wake {
        let wait = self.wait();
        tokio::select! {
            command = self.commands.recv() => Wake::from_command(command),
            _ = self.changes.recv() => self.after_change().await,
            () = tokio::time::sleep(wait) => Wake::Sync(false),
        }
    }

    async fn after_change(&mut self) -> Wake {
        while let Ok(Some(())) = tokio::time::timeout(Self::QUIET, self.changes.recv()).await {}
        Wake::Sync(false)
    }

    async fn sync_unless_paused(&mut self, allow_deletes: bool) {
        match self.paused.load(Ordering::SeqCst) {
            true => self.board.set_state(&self.id, PairState::Paused),
            false => self.sync_if_connected(allow_deletes).await,
        }
    }

    async fn sync_if_connected(&mut self, allow_deletes: bool) {
        match self.finder.find() {
            DriveSearch::Found(drive) => self.sync_drive(&drive, allow_deletes).await,
            DriveSearch::Unmarked(place) => self.board.set_state(
                &self.id,
                PairState::DriveUnconfirmed(place.display().to_string()),
            ),
            DriveSearch::Missing => self.board.set_state(&self.id, PairState::DriveMissing),
        }
    }

    async fn sync_drive(&mut self, drive: &Path, allow_deletes: bool) {
        self.follow(drive);
        match self.claim.check(&self.pair.remote).await {
            Ok(()) => self.sync(allow_deletes).await,
            Err(error) => self
                .board
                .set_state(&self.id, PairState::Failed(error.to_string())),
        }
    }

    fn follow(&mut self, drive: &Path) {
        self.move_to(drive);
        self.learn_place(drive);
    }

    fn move_to(&mut self, drive: &Path) {
        if self.pair.local.root() == drive {
            return;
        }
        self.pair.local = LocalRoot::new(drive);
        self.watch = FolderWatch::start(drive, self.change_sender.clone()).ok();
        self.board.set_drive(&self.id, drive.display().to_string());
    }

    fn learn_place(&mut self, drive: &Path) {
        let volume = self.finder.volume_of(drive).or_else(|| self.known_volume());
        if self.finder.matches(drive, volume.as_deref()) {
            return;
        }
        self.finder = self.finder.moved_to(drive, volume.as_deref());
        self.remember(drive, volume.as_deref());
    }

    fn known_volume(&self) -> Option<String> {
        self.finder.volume_id().map(str::to_string)
    }

    fn remember(&self, drive: &Path, volume: Option<&str>) {
        let place = DrivePlaceSaved::new(drive, self.finder.drive_id(), volume);
        let saved = self.book.switch_drive(&self.id, &place);
        saved
            .err()
            .into_iter()
            .for_each(|error| self.board.add_problem(&self.id, error.to_string()));
    }

    fn wait(&self) -> Duration {
        match self.finder.find() {
            DriveSearch::Found(_) => self.check_every,
            DriveSearch::Unmarked(_) | DriveSearch::Missing => Self::DRIVE_CHECK,
        }
    }

    async fn sync(&self, allow_deletes: bool) {
        self.board.set_state(&self.id, PairState::Syncing);
        let options = PassOptions {
            allow_mass_delete: allow_deletes,
            ..PassOptions::default()
        };
        let result = SyncPass::run(&self.pair, &options).await;
        self.board.finish(&self.id, result, Self::now_millis());
    }

    fn now_millis() -> i64 {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
    }
}
