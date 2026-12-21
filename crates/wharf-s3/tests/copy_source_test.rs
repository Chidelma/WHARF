use wharf_s3::CopySource;

#[test]
fn plain_keys_stay_readable() {
    assert_eq!(
        CopySource::text("photos", "2026/trip-1/a_b.jpg"),
        "photos/2026/trip-1/a_b.jpg"
    );
}

#[test]
fn spaces_and_other_bytes_are_encoded() {
    assert_eq!(
        CopySource::text("photos", "my file+é.txt"),
        "photos/my%20file%2B%C3%A9.txt"
    );
}
