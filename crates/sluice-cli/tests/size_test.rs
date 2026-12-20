use sluice_cli::Size;

#[test]
fn sizes_are_read_and_shown() {
    for text in ["5GB", "1TB", "500MB", "7KB", "1234B", "none"] {
        assert_eq!(text.parse::<Size>().unwrap().to_string(), text);
    }
}

#[test]
fn sizes_may_have_spaces_and_small_letters() {
    assert_eq!(
        "1500 mb".parse::<Size>().unwrap(),
        Size(Some(1_500_000_000))
    );
}

#[test]
fn wrong_sizes_are_refused() {
    for text in ["", "5", "GB", "-1GB", "0GB", "99999999999999TB"] {
        assert!(text.parse::<Size>().is_err(), "{text}");
    }
}
