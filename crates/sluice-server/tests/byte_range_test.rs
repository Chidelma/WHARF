use sluice_server::ByteRange;

#[test]
fn no_range_is_the_whole_file() {
    let range = ByteRange::of(None, 10);
    assert_eq!((range.part, range.asked), (0..10, false));
}

#[test]
fn a_range_has_a_first_and_last_byte() {
    let range = ByteRange::of(Some("bytes=2-5"), 10);
    assert_eq!(range.content_range().as_deref(), Some("bytes 2-5/10"));
    assert_eq!(range.length(), 4);
}

#[test]
fn an_open_range_goes_to_the_end() {
    assert_eq!(ByteRange::of(Some("bytes=4-"), 10).part, 4..10);
}

#[test]
fn a_range_from_the_end_counts_back() {
    assert_eq!(ByteRange::of(Some("bytes=-3"), 10).part, 7..10);
}

#[test]
fn a_range_past_the_end_is_cut() {
    assert_eq!(
        ByteRange::of(Some("bytes=4-18446744073709551615"), 10).part,
        4..10
    );
}

#[test]
fn a_range_that_makes_no_sense_is_the_whole_file() {
    let ranges = ["bytes=20-30", "bytes=5-2", "lines=1-2", "bytes=a-b"];
    assert_eq!(
        ranges.map(|text| ByteRange::of(Some(text), 10).part),
        [0..10, 0..10, 0..10, 0..10]
    );
}
