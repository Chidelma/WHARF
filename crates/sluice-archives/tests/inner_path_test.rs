use sluice_archives::InnerPath;

#[test]
fn extra_separators_and_dots_are_removed() {
    assert_eq!(
        InnerPath::clean("./Photos//2024\\a.jpg"),
        Some(String::from("Photos/2024/a.jpg"))
    );
}

#[test]
fn a_start_at_the_root_stays_inside() {
    assert_eq!(
        InnerPath::clean("/etc/passwd"),
        Some(String::from("etc/passwd"))
    );
}

#[test]
fn a_path_that_leads_up_is_refused() {
    assert_eq!(InnerPath::clean("Photos/../../a.jpg"), None);
}

#[test]
fn an_empty_path_is_refused() {
    assert_eq!(InnerPath::clean("./"), None);
}
