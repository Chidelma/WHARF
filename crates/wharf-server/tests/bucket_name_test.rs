use wharf_server::BucketName;

#[test]
fn plain_name_is_allowed() {
    assert!(BucketName::check("photos").is_ok());
}

#[test]
fn name_with_dots_and_hyphens_is_allowed() {
    assert!(BucketName::check("family.photos-2026").is_ok());
}

#[test]
fn short_name_is_refused() {
    assert!(BucketName::check("ab").is_err());
}

#[test]
fn long_name_is_refused() {
    assert!(BucketName::check(&"a".repeat(64)).is_err());
}

#[test]
fn capital_letters_are_refused() {
    assert!(BucketName::check("Photos").is_err());
}

#[test]
fn spaces_are_refused() {
    assert!(BucketName::check("my photos").is_err());
}

#[test]
fn hyphen_at_the_start_is_refused() {
    assert!(BucketName::check("-photos").is_err());
}

#[test]
fn dot_at_the_end_is_refused() {
    assert!(BucketName::check("photos.").is_err());
}

#[test]
fn refusal_names_the_bucket() {
    let error = BucketName::check("Bad Name").unwrap_err();
    assert!(error.to_string().contains("Bad Name"));
}
