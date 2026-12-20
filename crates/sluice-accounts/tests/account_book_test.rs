use sluice_accounts::{Account, AccountBook, Session};

fn book() -> AccountBook {
    AccountBook {
        accounts: vec![Account {
            name: String::from("Ada"),
            password: String::new(),
            admin: false,
            network: false,
        }],
        sessions: vec![Session {
            token: String::from("abc"),
            name: String::from("ada"),
            ends_at: 100,
        }],
    }
}

#[test]
fn a_session_works_before_its_end() {
    assert!(book().signed_in("abc", 99).is_some());
}

#[test]
fn a_session_stops_at_its_end() {
    assert!(book().signed_in("abc", 100).is_none());
}

#[test]
fn ended_sessions_are_dropped() {
    let mut book = book();
    book.drop_ended(100);
    assert!(book.sessions.is_empty());
}
