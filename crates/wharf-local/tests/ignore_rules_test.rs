use wharf_local::IgnoreRules;

#[test]
fn git_folders_are_ignored_by_default() {
    assert!(IgnoreRules::default().is_ignored(".git"));
}

#[test]
fn office_lock_files_are_ignored_by_default() {
    assert!(IgnoreRules::default().is_ignored("~$budget.xlsx"));
}

#[test]
fn downloads_in_progress_are_ignored_by_default() {
    assert!(IgnoreRules::default().is_ignored("movie.mp4.wharf-part"));
}

#[test]
fn ordinary_names_are_kept() {
    assert!(!IgnoreRules::default().is_ignored("budget.xlsx"));
}

#[test]
fn an_added_prefix_is_ignored() {
    let mut rules = IgnoreRules::empty();
    rules.add_prefix("draft-");
    assert!(rules.is_ignored("draft-letter.md"));
}

#[test]
fn an_added_suffix_is_ignored() {
    let mut rules = IgnoreRules::empty();
    rules.add_suffix(".log");
    assert!(rules.is_ignored("server.log"));
}

#[test]
fn a_path_inside_an_ignored_folder_is_ignored() {
    let path = wharf_core::RelativePath::parse("project/.git/HEAD").unwrap();
    assert!(IgnoreRules::default().is_ignored_path(&path));
}

#[test]
fn an_ordinary_path_is_kept() {
    let path = wharf_core::RelativePath::parse("project/src/main.rs").unwrap();
    assert!(!IgnoreRules::default().is_ignored_path(&path));
}

#[test]
fn browser_downloads_and_temporary_files_are_ignored_in_any_case() {
    let rules = IgnoreRules::default();
    assert!(rules.is_ignored("film.mp4.crdownload"));
    assert!(rules.is_ignored("Film.mp4.download"));
    assert!(rules.is_ignored("setup.exe.PART"));
    assert!(rules.is_ignored("video.partial"));
    assert!(rules.is_ignored("~WRL0001.tmp"));
    assert!(rules.is_ignored("cache.TEMP"));
    assert!(rules.is_ignored(".~lock.letter.odt#"));
    assert!(rules.is_ignored(".~letter.odt"));
}

#[test]
fn google_drive_temporary_folders_are_ignored() {
    assert!(IgnoreRules::default().is_ignored(".tmp.driveupload"));
    assert!(IgnoreRules::default().is_ignored(".tmp.drivedownload"));
}

#[test]
fn an_excel_temporary_file_name_is_recognised() {
    assert!(IgnoreRules::is_temporary_file_name("A1B2C3D4"));
    assert!(IgnoreRules::is_temporary_file_name("deadbeef"));
}

#[test]
fn names_like_dates_or_words_are_not_temporary_files() {
    assert!(!IgnoreRules::is_temporary_file_name("20261217"));
    assert!(!IgnoreRules::is_temporary_file_name("A1B2C3D4.xlsx"));
    assert!(!IgnoreRules::is_temporary_file_name("Holidays"));
    assert!(!IgnoreRules::is_temporary_file_name("A1B2C3D"));
}

#[test]
fn an_excel_temporary_file_path_is_ignored_but_not_a_folder_with_that_name() {
    let file = wharf_core::RelativePath::parse("reports/A1B2C3D4").unwrap();
    let inside = wharf_core::RelativePath::parse("A1B2C3D4/report.xlsx").unwrap();
    assert!(IgnoreRules::default().is_ignored_path(&file));
    assert!(!IgnoreRules::default().is_ignored_path(&inside));
}
