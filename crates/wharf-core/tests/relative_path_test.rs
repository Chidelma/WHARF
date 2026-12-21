use wharf_core::{PathError, RelativePath};

fn accepted(text: &str) -> String {
    RelativePath::parse(text).unwrap().as_str().to_string()
}

fn rejected(text: &str) -> PathError {
    RelativePath::parse(text).unwrap_err()
}

#[test]
fn accepts_a_file_name() {
    assert_eq!(accepted("notes.txt"), "notes.txt");
}

#[test]
fn accepts_a_nested_path() {
    assert_eq!(accepted("photos/2026/beach.jpg"), "photos/2026/beach.jpg");
}

#[test]
fn accepts_names_with_spaces_and_accents() {
    assert_eq!(accepted("Mes documents/été.md"), "Mes documents/été.md");
}

#[test]
fn accepts_names_that_start_with_dots() {
    assert_eq!(accepted(".config/..hidden"), ".config/..hidden");
}

#[test]
fn rejects_an_empty_path() {
    assert!(matches!(rejected(""), PathError::BadSegment { .. }));
}

#[test]
fn rejects_a_leading_slash() {
    assert!(matches!(
        rejected("/etc/passwd"),
        PathError::BadSegment { .. }
    ));
}

#[test]
fn rejects_a_trailing_slash() {
    assert!(matches!(rejected("photos/"), PathError::BadSegment { .. }));
}

#[test]
fn rejects_a_double_slash() {
    assert!(matches!(
        rejected("photos//beach.jpg"),
        PathError::BadSegment { .. }
    ));
}

#[test]
fn rejects_a_dot_segment() {
    assert!(matches!(
        rejected("photos/./beach.jpg"),
        PathError::BadSegment { .. }
    ));
}

#[test]
fn rejects_a_parent_segment() {
    assert!(matches!(
        rejected("photos/../../secret"),
        PathError::BadSegment { .. }
    ));
}

#[test]
fn rejects_a_backslash() {
    assert!(matches!(
        rejected("photos\\..\\secret"),
        PathError::ForbiddenCharacter { .. }
    ));
}

#[test]
fn rejects_a_null_character() {
    assert!(matches!(
        rejected("notes\0.txt"),
        PathError::ForbiddenCharacter { .. }
    ));
}

#[test]
fn error_message_names_the_path() {
    assert!(rejected("a/../b").to_string().contains("a/../b"));
}

#[test]
fn paths_sort_by_text() {
    assert!(RelativePath::parse("a/b").unwrap() < RelativePath::parse("b").unwrap());
}

#[test]
fn segments_split_at_slashes() {
    let path = RelativePath::parse("a/b/c.txt").unwrap();
    assert_eq!(path.segments().collect::<Vec<_>>(), vec!["a", "b", "c.txt"]);
}

#[test]
fn file_name_is_the_last_segment() {
    assert_eq!(
        RelativePath::parse("a/b/c.txt").unwrap().file_name(),
        "c.txt"
    );
}
