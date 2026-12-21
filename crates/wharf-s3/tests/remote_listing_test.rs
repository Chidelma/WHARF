use wharf_core::{RelativePath, RemoteObject};
use wharf_s3::{AccessKey, RemoteListing};

#[test]
fn a_key_without_a_path_is_skipped() {
    let mut listing = RemoteListing::default();
    listing.add("photos/", None, RemoteObject::new(0, "tag"));
    assert_eq!(listing.skipped, vec!["photos/".to_string()]);
}

#[test]
fn a_key_with_a_path_is_kept() {
    let mut listing = RemoteListing::default();
    let path = RelativePath::parse("a.txt").unwrap();
    listing.add("a.txt", Some(path.clone()), RemoteObject::new(1, "tag"));
    assert_eq!(
        listing.objects.get(&path),
        Some(&RemoteObject::new(1, "tag"))
    );
}

#[test]
fn debug_text_hides_the_secret() {
    let text = format!("{:?}", AccessKey::new("id", "very-secret"));
    assert!(!text.contains("very-secret"));
}

#[test]
fn objects_without_tags_are_named() {
    let mut listing = RemoteListing::default();
    let path = RelativePath::parse("a.txt").unwrap();
    listing.add("a.txt", Some(path.clone()), RemoteObject::new(1, ""));
    listing.add(
        "b.txt",
        RelativePath::parse("b.txt").ok(),
        RemoteObject::new(1, "tag"),
    );
    assert_eq!(listing.paths_without_tags(), vec![path]);
}

#[test]
fn replace_with_none_removes_the_object() {
    let mut listing = RemoteListing::default();
    let path = RelativePath::parse("a.txt").unwrap();
    listing.add("a.txt", Some(path.clone()), RemoteObject::new(1, ""));
    listing.replace(path, None);
    assert!(listing.objects.is_empty());
}
