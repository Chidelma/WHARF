use wharf_s3::EtagText;

#[test]
fn a_bare_etag_gets_quotes() {
    assert_eq!(EtagText::quoted("abc123"), "\"abc123\"");
}

#[test]
fn a_quoted_etag_stays_the_same() {
    assert_eq!(EtagText::quoted("\"abc123\""), "\"abc123\"");
}

#[test]
fn a_multipart_etag_keeps_its_part_count() {
    assert_eq!(EtagText::quoted("abc-3"), "\"abc-3\"");
}

#[test]
fn spaces_around_an_etag_are_dropped() {
    assert_eq!(EtagText::quoted(" \"abc\" "), "\"abc\"");
}

#[test]
fn a_missing_etag_stays_empty() {
    assert_eq!(EtagText::quoted(""), "");
}
