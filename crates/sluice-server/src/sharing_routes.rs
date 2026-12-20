use std::collections::BTreeMap;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use sluice_accounts::{AccountName, Share, ShareLevel, SharePlace};
use sluice_files::DriveRoot;

use crate::{
    BlockingWork, BrowseError, FolderQuery, PeopleBoard, Places, ServerState, SharingRequest,
    SharingView, SpaceView, Visitor,
};

pub struct SharingRoutes;

type Shared = State<Arc<ServerState>>;
type Answer = Result<Json<SharingView>, BrowseError>;

impl SharingRoutes {
    const NO_SUCH_PERSON: &'static str = "There is no account with this name";

    pub async fn view(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Query(query): Query<FolderQuery>,
    ) -> Answer {
        let place = Places::new(state.catalog(), &visitor).share_place(&id, &query.path)?;
        Ok(Json(Self::view_of(&state.catalog().people(), &place)))
    }

    pub async fn save(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(request): Json<SharingRequest>,
    ) -> Answer {
        let view = BlockingWork::run(move || Self::keep(&state, &visitor, &id, &request)).await?;
        Ok(Json(view))
    }

    pub async fn space(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
    ) -> Result<Json<SpaceView>, BrowseError> {
        let spot = Places::new(state.catalog(), &visitor).counted(&id)?;
        let rule = state.space_rule();
        let limits = rule.limits();
        let used_bytes = BlockingWork::run(move || Ok(rule.used(&spot))).await?;
        Ok(Json(SpaceView {
            used_bytes,
            person_bytes: limits.person_bytes,
            file_bytes: limits.file_bytes,
        }))
    }

    fn keep(
        state: &ServerState,
        visitor: &Visitor,
        id: &str,
        request: &SharingRequest,
    ) -> Result<SharingView, BrowseError> {
        let places = Places::new(state.catalog(), visitor);
        let place = places.share_place(id, &request.path)?;
        DriveRoot::open(&places.write(id, "")?.root)?.item(&request.path)?;
        let people = state.catalog().people();
        Self::check_names(&people, &request.people)?;
        people
            .shares()
            .change(|book| book.set(&place, request.everyone, &request.people))?;
        Ok(Self::view_of(&people, &place))
    }

    fn check_names(
        people: &PeopleBoard,
        chosen: &BTreeMap<String, ShareLevel>,
    ) -> Result<(), BrowseError> {
        match chosen.keys().all(|name| people.full_name(name).is_some()) {
            true => Ok(()),
            false => Err(BrowseError::BadSetting(String::from(Self::NO_SUCH_PERSON))),
        }
    }

    fn view_of(people: &PeopleBoard, place: &SharePlace) -> SharingView {
        let book = people.shares().book();
        let share = book.at(place);
        let names = people.accounts().people().into_iter();
        SharingView {
            everyone: share.and_then(|share| share.everyone),
            people: share.map_or_else(BTreeMap::new, |share| Self::named(people, share)),
            names: names
                .map(|person| person.name)
                .filter(|name| !AccountName::same(name, &place.owner))
                .collect(),
        }
    }

    fn named(people: &PeopleBoard, share: &Share) -> BTreeMap<String, ShareLevel> {
        share
            .people
            .iter()
            .filter_map(|(key, level)| Some((people.full_name(key)?, *level)))
            .collect()
    }
}
