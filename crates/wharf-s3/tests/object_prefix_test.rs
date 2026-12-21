use wharf_core::RelativePath;
use wharf_s3::ObjectPrefix;

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

#[test]
fn an_empty_prefix_uses_the_path_as_the_key() {
    assert_eq!(
        ObjectPrefix::parse("").unwrap().key_for(&path("a/b.txt")),
        "a/b.txt"
    );
}

#[test]
fn a_prefix_gets_one_trailing_slash() {
    assert_eq!(ObjectPrefix::parse("laptop//").unwrap().as_str(), "laptop/");
}

#[test]
fn a_prefix_goes_before_the_path() {
    assert_eq!(
        ObjectPrefix::parse("backups/laptop")
            .unwrap()
            .key_for(&path("a.txt")),
        "backups/laptop/a.txt"
    );
}

#[test]
fn an_unsafe_prefix_is_refused() {
    assert!(ObjectPrefix::parse("../other").is_err());
}

#[test]
fn a_key_maps_back_to_its_path() {
    assert_eq!(
        ObjectPrefix::parse("laptop")
            .unwrap()
            .path_for("laptop/a/b.txt"),
        Some(path("a/b.txt"))
    );
}

#[test]
fn a_folder_marker_has_no_path() {
    assert_eq!(ObjectPrefix::parse("").unwrap().path_for("photos/"), None);
}

#[test]
fn an_escaping_key_has_no_path() {
    assert_eq!(
        ObjectPrefix::parse("").unwrap().path_for("../../.ssh/keys"),
        None
    );
}

#[test]
fn a_key_outside_the_prefix_has_no_path() {
    assert_eq!(
        ObjectPrefix::parse("laptop")
            .unwrap()
            .path_for("phone/a.txt"),
        None
    );
}
