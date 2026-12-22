use std::collections::BTreeMap;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use wharf_accounts::{AccountName, Share, ShareBook, ShareLevel, SharePlace};
use wharf_files::DriveRoot;

use crate::{
    BlockingWork, BrowseError, FolderQuery, PeopleBoard, Places, ServerState, SharingLook,
    SharingManyRequest, SharingPaths, SharingRequest, SharingView, Visitor,
};

pub struct SharingRoutes;

type Shared = State<Arc<ServerState>>;
type Answer = Result<Json<SharingView>, BrowseError>;
type Settings = (Option<ShareLevel>, BTreeMap<String, ShareLevel>);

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

    pub async fn look(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(look): Json<SharingLook>,
    ) -> Answer {
        let places = Places::new(state.catalog(), &visitor);
        let chosen = Self::places_of(&places, &id, &look.paths)?;
        Ok(Json(Self::view_of_all(&state.catalog().people(), &chosen)))
    }

    pub async fn save_many(
        State(state): Shared,
        Extension(visitor): Extension<Visitor>,
        Path(id): Path<String>,
        Json(request): Json<SharingManyRequest>,
    ) -> Answer {
        let view =
            BlockingWork::run(move || Self::keep_many(&state, &visitor, &id, &request)).await?;
        Ok(Json(view))
    }

    fn keep_many(
        state: &ServerState,
        visitor: &Visitor,
        id: &str,
        request: &SharingManyRequest,
    ) -> Result<SharingView, BrowseError> {
        let places = Places::new(state.catalog(), visitor);
        let paths = SharingPaths::check(&request.paths)?;
        let chosen = Self::places_of(&places, id, &paths)?;
        let root = DriveRoot::open(&places.write(id, "")?.root)?;
        paths
            .iter()
            .try_for_each(|path| root.item(path).map(drop))?;
        let people = state.catalog().people();
        Self::check_names(&people, &request.people)?;
        people.shares().change(|book| {
            chosen
                .iter()
                .for_each(|place| book.set(place, request.everyone, &request.people));
        })?;
        Ok(Self::view_of_all(&people, &chosen))
    }

    fn places_of(
        places: &Places<'_>,
        id: &str,
        paths: &[String],
    ) -> Result<Vec<SharePlace>, BrowseError> {
        SharingPaths::check(paths)?
            .iter()
            .map(|path| places.share_place(id, path))
            .collect()
    }

    fn view_of_all(people: &PeopleBoard, chosen: &[SharePlace]) -> SharingView {
        let book = people.shares().book();
        let first = Self::settings_in(people, &book, &chosen[0]);
        let mixed = chosen
            .iter()
            .any(|place| Self::settings_in(people, &book, place) != first);
        let shown = Self::shown(first, mixed);
        SharingView {
            everyone: shown.0,
            people: shown.1,
            names: Self::names_for(people, &chosen[0]),
            mixed,
        }
    }

    fn shown(settings: Settings, mixed: bool) -> Settings {
        match mixed {
            true => (None, BTreeMap::new()),
            false => settings,
        }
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
        Self::view_of_all(people, std::slice::from_ref(place))
    }

    fn settings_in(people: &PeopleBoard, book: &ShareBook, place: &SharePlace) -> Settings {
        let share = book.at(place);
        (
            share.and_then(|share| share.everyone),
            share.map_or_else(BTreeMap::new, |share| Self::named(people, share)),
        )
    }

    fn names_for(people: &PeopleBoard, place: &SharePlace) -> Vec<String> {
        people
            .accounts()
            .people()
            .into_iter()
            .map(|person| person.name)
            .filter(|name| !AccountName::same(name, &place.owner))
            .collect()
    }

    fn named(people: &PeopleBoard, share: &Share) -> BTreeMap<String, ShareLevel> {
        share
            .people
            .iter()
            .filter_map(|(key, level)| Some((people.full_name(key)?, *level)))
            .collect()
    }
}
