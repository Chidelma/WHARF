use sluice_accounts::{AccountError, AccountName};

fn refused(name: &str) -> bool {
    AccountName::check(name) == Err(AccountError::BadName)
}

#[test]
fn a_plain_name_is_kept_without_outer_spaces() {
    assert_eq!(
        AccountName::check("  Ada Obi "),
        Ok(String::from("Ada Obi"))
    );
}

#[test]
fn a_name_may_use_letters_of_any_language() {
    assert_eq!(
        AccountName::check("Zoë-山田_2"),
        Ok(String::from("Zoë-山田_2"))
    );
}

#[test]
fn an_empty_name_is_refused() {
    assert!(refused("   "));
}

#[test]
fn a_name_with_a_slash_is_refused() {
    assert!(refused("ada/obi"));
}

#[test]
fn a_name_with_a_backslash_is_refused() {
    assert!(refused("ada\\obi"));
}

#[test]
fn a_name_of_dots_is_refused() {
    assert!(refused(".."));
}

#[test]
fn a_hidden_name_is_refused() {
    assert!(refused(".sluice"));
}

#[test]
fn a_name_that_ends_with_a_dot_is_refused() {
    assert!(refused("ada."));
}

#[test]
fn a_long_name_is_refused() {
    assert!(refused(&"a".repeat(33)));
}

#[test]
fn a_windows_device_name_is_refused() {
    assert!(refused("Con"));
}

#[test]
fn a_windows_device_name_with_an_ending_is_refused() {
    assert!(refused("lpt1.txt"));
}

#[test]
fn a_name_that_starts_like_a_device_is_allowed() {
    assert!(AccountName::check("Conny").is_ok());
}

#[test]
fn capital_letters_do_not_make_a_new_name() {
    assert!(AccountName::same("Ada", "aDA "));
}
