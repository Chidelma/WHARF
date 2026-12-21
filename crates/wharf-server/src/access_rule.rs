use crate::{BrowseError, PlaceId, Visitor};

pub struct AccessRule;

impl AccessRule {
    const API: &'static str = "/api/";
    const OPEN: [&'static str; 2] = ["/api/health", "/api/session"];
    const OWN_LISTS: [&'static str; 4] = [
        "/api/drives",
        "/api/recent",
        "/api/jobs",
        "/api/mirrors/watch",
    ];
    const JOBS: &'static str = "/api/jobs/";
    const DRIVES: &'static str = "/api/drives/";
    const SHARING: &'static str = "share";
    const HOME: &'static str = "/";
    const SIGN_IN: &'static str = "/signin";
    const ACCOUNT: &'static str = "/account";
    const SETTINGS: &'static str = "/settings";
    const INDEX: &'static str = "/index.html";

    pub fn check(visitor: &Visitor, path: &str) -> Result<(), BrowseError> {
        let open = !path.starts_with(Self::API) || Self::OPEN.contains(&path);
        match visitor {
            _ if open => Ok(()),
            Visitor::Admin { .. } | Visitor::Machine { .. } => Ok(()),
            Visitor::Person { .. } => Self::check_person(path),
            Visitor::Refused { .. } | Visitor::Nobody => Err(BrowseError::SignInNeeded),
        }
    }

    pub fn other_page(visitor: &Visitor, path: &str) -> Option<&'static str> {
        let page = path.trim_end_matches(Self::INDEX).trim_end_matches('/');
        Self::old_page(page).or_else(|| Self::page_for(visitor, page))
    }

    fn old_page(page: &str) -> Option<&'static str> {
        (page == Self::ACCOUNT).then_some(Self::SIGN_IN)
    }

    fn page_for(visitor: &Visitor, page: &str) -> Option<&'static str> {
        match visitor {
            Visitor::Refused { .. } | Visitor::Nobody => Self::page_for_nobody(page),
            Visitor::Person { .. } => Self::home_when(page == Self::SETTINGS),
            Visitor::Admin { .. } | Visitor::Machine { .. } => None,
        }
    }

    fn page_for_nobody(page: &str) -> Option<&'static str> {
        ["", Self::SETTINGS]
            .contains(&page)
            .then_some(Self::SIGN_IN)
    }

    fn home_when(leave: bool) -> Option<&'static str> {
        leave.then_some(Self::HOME)
    }

    fn check_person(path: &str) -> Result<(), BrowseError> {
        let allowed = [
            Self::OWN_LISTS.contains(&path),
            path.starts_with(Self::JOBS),
            Self::is_at_home(path),
        ];
        allowed
            .contains(&true)
            .then_some(())
            .ok_or(BrowseError::NotLocal)
    }

    fn is_at_home(path: &str) -> bool {
        path.strip_prefix(Self::DRIVES)
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(drive, action)| PlaceId::is_for_people(drive) && action != Self::SHARING)
    }
}
