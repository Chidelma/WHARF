use sluice_server::MachineLogin;

#[test]
fn the_sign_in_is_off_in_a_container() {
    assert!(!MachineLogin::system(true).is_on());
}

#[test]
fn a_switched_off_login_refuses_everyone() {
    assert!(!MachineLogin::off().matches("kestrel", "anything"));
}

#[test]
fn only_the_given_user_and_password_fit() {
    let login = MachineLogin::fixed("kestrel", "the right word");
    assert!(login.matches("kestrel", "the right word"));
    assert!(!login.matches("kestrel", "a wrong word"));
    assert!(!login.matches("root", "the right word"));
}

#[test]
fn another_name_than_the_running_user_never_reaches_the_computer() {
    assert!(!MachineLogin::system(false).matches("sluice-no-such-user-w33", "x"));
}

#[cfg(unix)]
#[test]
fn the_computer_refuses_a_user_it_does_not_know() {
    assert!(!sluice_server::PamLogin::check(
        "sluice-no-such-user-w33",
        "x"
    ));
}

#[cfg(unix)]
#[test]
fn the_running_user_is_found() {
    let user = sluice_server::UnixAccount::user();
    assert!(user.is_some_and(|name| !name.is_empty()));
}

#[cfg(target_os = "macos")]
#[test]
fn the_sign_in_is_on_outside_a_container_on_a_mac() {
    assert!(MachineLogin::system(false).is_on());
}

#[cfg(windows)]
#[test]
fn the_running_user_is_found_on_windows() {
    let user = sluice_server::WindowsLogin::user();
    assert!(user.is_some_and(|name| !name.is_empty()));
}

#[cfg(windows)]
#[test]
fn windows_refuses_a_user_it_does_not_know() {
    assert!(!sluice_server::WindowsLogin::check(
        "sluice-no-such-user-w33",
        "x"
    ));
}
