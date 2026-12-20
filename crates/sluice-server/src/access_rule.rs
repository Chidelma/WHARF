use crate::{BrowseError, VaultKey, Visitor};

pub struct AccessRule;

impl AccessRule {
    const API: &'static str = "/api/";
    const OPEN: [&'static str; 4] = [
        "/api/health",
        "/api/session",
        "/api/session/password",
        "/api/people",
    ];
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
            Visitor::Admin { .. } => Ok(()),
            Visitor::Person { vault, .. } => Self::check_person(vault, path),
            Visitor::Refused { .. } | Visitor::Nobody => Err(BrowseError::SignInNeeded),
        }
    }

    pub fn other_page(visitor: &Visitor, path: &str) -> Option<&'static str> {
        let page = path.trim_end_matches(Self::INDEX).trim_end_matches('/');
        match visitor {
            Visitor::Refused { .. } | Visitor::Nobody => Self::page_for_nobody(page),
            Visitor::Person { .. } => Self::page_for_person(page),
            Visitor::Admin { name } => Self::page_for_admin(name.is_some(), page),
        }
    }

    fn page_for_nobody(page: &str) -> Option<&'static str> {
        ["", Self::ACCOUNT, Self::SETTINGS]
            .contains(&page)
            .then_some(Self::SIGN_IN)
    }

    fn page_for_person(page: &str) -> Option<&'static str> {
        Self::home_when([Self::SIGN_IN, Self::SETTINGS].contains(&page))
    }

    fn page_for_admin(named: bool, page: &str) -> Option<&'static str> {
        let (closed, open) = match named {
            true => (Self::SIGN_IN, Self::HOME),
            false => (Self::ACCOUNT, Self::SIGN_IN),
        };
        (page == closed).then_some(open)
    }

    fn home_when(leave: bool) -> Option<&'static str> {
        leave.then_some(Self::HOME)
    }

    fn check_person(vault: &str, path: &str) -> Result<(), BrowseError> {
        let allowed = [
            Self::OWN_LISTS.contains(&path),
            path.starts_with(Self::JOBS),
            Self::is_at_home(vault, path),
        ];
        allowed
            .contains(&true)
            .then_some(())
            .ok_or(BrowseError::NotLocal)
    }

    fn is_at_home(vault: &str, path: &str) -> bool {
        path.strip_prefix(Self::DRIVES)
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(drive, action)| {
                [vault, VaultKey::SHARED].contains(&drive) && action != Self::SHARING
            })
    }
}
