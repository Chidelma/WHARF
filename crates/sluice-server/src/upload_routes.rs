use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use sluice_files::{ClashRule, DriveRoot, ItemName, UploadFile, UploadStart};

use crate::{
    BlockingWork, BrowseError, PathsAnswer, Places, ServerState, SpaceHold, SpaceRule, Spot,
    UploadQuery, UploadState, UploadWork, Visitor,
};

pub struct UploadRoutes;

type Shared = State<Arc<ServerState>>;

impl UploadRoutes {
    const ONE_VERSION: &'static str = "A second copy cannot be kept next to a shared file. Choose Replace, or put the copy in My files";

    pub async fn check(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(start): Json<UploadStart>,
    ) -> Result<Json<UploadState>, BrowseError> {
        let (spot, start) = Self::place(&state, &visitor, &id, start)?;
        let rule = state.space_rule();
        let upload = BlockingWork::run(move || Self::room(&rule, &spot, start))
            .await?
            .0;
        Ok(Json(UploadState {
            offset: upload.offset(),
            clash: upload.clashes(),
        }))
    }

    pub async fn send(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Query(query): Query<UploadQuery>,
        body: Body,
    ) -> Result<Json<PathsAnswer>, BrowseError> {
        let (clash, offset) = (query.clash, query.offset);
        let title = format!("Uploading {}", query.name);
        Self::check_version(&id, &query.path, clash)?;
        let (spot, start) = Self::place(&state, &visitor, &id, query.start())?;
        let rule = state.space_rule();
        let keeper = state.catalog().share_keeper();
        let (upload, held) = BlockingWork::run(move || {
            keeper.new_at(&spot.full().join(&start.name))?;
            Self::room(&rule, &spot, start)
        })
        .await?;
        let upload = Arc::new(upload);
        let job = state.jobs().start(visitor.owner(), title);
        job.progress.set_total(upload.size());
        job.progress.add_done(upload.offset());
        let work = UploadWork {
            upload,
            job,
            clash,
            held,
        };
        let saving = tokio::spawn(work.run(offset, body.into_data_stream()));
        let placed = saving
            .await
            .map_err(|error| BrowseError::Unreadable(error.to_string()))?;
        Ok(Json(PathsAnswer {
            paths: placed?.into_iter().collect(),
        }))
    }

    fn place(
        state: &ServerState,
        visitor: &Visitor,
        id: &str,
        start: UploadStart,
    ) -> Result<(Spot, UploadStart), BrowseError> {
        ItemName::check(&start.name)?;
        let places = Places::new(state.catalog(), visitor);
        let (spot, name) = places.upload(id, &start.path, &start.name)?;
        let path = spot.path.clone();
        Ok((
            spot,
            UploadStart {
                path,
                name,
                ..start
            },
        ))
    }

    fn check_version(id: &str, path: &str, clash: ClashRule) -> Result<(), BrowseError> {
        match Places::is_shared_list(id, path) && clash == ClashRule::KeepBoth {
            true => Err(BrowseError::NotYours(Self::ONE_VERSION)),
            false => Ok(()),
        }
    }

    fn room(
        rule: &SpaceRule,
        spot: &Spot,
        start: UploadStart,
    ) -> Result<(UploadFile, Option<SpaceHold>), BrowseError> {
        rule.check_file(spot, start.size)?;
        let upload = UploadFile::open(&DriveRoot::open(&spot.root)?, start)?;
        let held = rule.hold(spot, upload.size().saturating_sub(upload.offset()))?;
        Ok((upload, held))
    }
}
