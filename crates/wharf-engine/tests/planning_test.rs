use std::collections::{BTreeMap, BTreeSet};

use wharf_core::{LocalFile, RelativePath, RemoteObject, SyncAction, SyncRecord, SyncedFile};
use wharf_engine::{
    CalendarDay, CaseClash, DeleteGuard, EngineError, EtagDigest, PassOptions, PassPlan, TrashBin,
};
use wharf_local::IgnoreRules;

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

fn paths(texts: &[&str]) -> BTreeSet<RelativePath> {
    texts.iter().map(|text| path(text)).collect()
}

#[test]
fn names_that_differ_only_in_case_clash() {
    assert_eq!(
        CaseClash::find(&paths(&["Report.md", "report.md", "other.md"])),
        paths(&["Report.md", "report.md"])
    );
}

#[test]
fn distinct_names_do_not_clash() {
    assert!(CaseClash::find(&paths(&["a.md", "b.md"])).is_empty());
}

#[test]
fn a_plain_etag_gives_its_md5() {
    assert_eq!(
        EtagDigest::md5_hex("\"5D41402ABC4B2A76B9719D911017C592\""),
        Some("5d41402abc4b2a76b9719d911017c592".to_string())
    );
}

#[test]
fn a_multipart_etag_gives_no_md5() {
    assert_eq!(
        EtagDigest::md5_hex("\"5d41402abc4b2a76b9719d911017c592-3\""),
        None
    );
}

#[test]
fn a_plan_leaves_out_unchanged_files_and_clashes() {
    let local = BTreeMap::from([
        (path("same.txt"), LocalFile::new(1, 1)),
        (path("new.txt"), LocalFile::new(1, 1)),
        (path("A.txt"), LocalFile::new(1, 1)),
    ]);
    let remote = BTreeMap::from([
        (path("same.txt"), RemoteObject::new(1, "tag")),
        (path("a.txt"), RemoteObject::new(1, "tag")),
    ]);
    let mut record = SyncRecord::new();
    record.set(
        path("same.txt"),
        SyncedFile::new(LocalFile::new(1, 1), RemoteObject::new(1, "tag")),
    );
    let plan = PassPlan::build(&local, &remote, &record, &IgnoreRules::default());
    assert_eq!(plan.steps.len(), 1);
    assert_eq!(plan.steps[0].path, path("new.txt"));
    assert_eq!(plan.steps[0].action, SyncAction::Upload);
    assert_eq!(plan.clashes, vec![path("A.txt"), path("a.txt")]);
}

#[test]
fn a_few_deletes_pass_the_guard() {
    let mut record = SyncRecord::new();
    record.set(
        path("a.txt"),
        SyncedFile::new(LocalFile::new(1, 1), RemoteObject::new(1, "tag")),
    );
    let remote = BTreeMap::from([(path("a.txt"), RemoteObject::new(1, "tag"))]);
    let plan = PassPlan::build(&BTreeMap::new(), &remote, &record, &IgnoreRules::default());
    assert!(DeleteGuard::check(&plan, record.len(), &PassOptions::default()).is_ok());
}

#[test]
fn many_deletes_on_the_drive_trip_the_guard() {
    let mut record = SyncRecord::new();
    let mut remote = BTreeMap::new();
    for number in 0..30 {
        let name = path(&format!("f{number}.txt"));
        record.set(
            name.clone(),
            SyncedFile::new(LocalFile::new(1, 1), RemoteObject::new(1, "tag")),
        );
        remote.insert(name, RemoteObject::new(1, "tag"));
    }
    let plan = PassPlan::build(&BTreeMap::new(), &remote, &record, &IgnoreRules::default());
    let result = DeleteGuard::check(&plan, record.len(), &PassOptions::default());
    assert!(matches!(
        result,
        Err(EngineError::TooManyDeletes {
            count: 30,
            total: 30
        })
    ));
}

#[test]
fn the_deleted_area_is_left_out_of_the_plan() {
    let remote = BTreeMap::from([(
        path(".wharf-deleted/2026-12-01/a.txt"),
        RemoteObject::new(1, "tag"),
    )]);
    let plan = PassPlan::build(
        &BTreeMap::new(),
        &remote,
        &SyncRecord::new(),
        &IgnoreRules::default(),
    );
    assert!(plan.steps.is_empty());
}

#[test]
fn a_day_prints_as_year_month_day() {
    assert_eq!(CalendarDay::from_days(0).text(), "1970-01-01");
    assert_eq!(CalendarDay::from_days(20_804).text(), "2026-12-17");
    assert_eq!(CalendarDay::from_days(11_016).text(), "2000-02-29");
}

#[test]
fn a_day_reads_back_from_its_text() {
    assert_eq!(
        CalendarDay::parse("2026-12-17"),
        Some(CalendarDay::from_days(20_804))
    );
    assert_eq!(
        CalendarDay::parse("2000-02-29"),
        Some(CalendarDay::from_days(11_016))
    );
}

#[test]
fn a_wrong_day_does_not_parse() {
    assert_eq!(CalendarDay::parse("2026-02-30"), None);
    assert_eq!(CalendarDay::parse("2026-12"), None);
    assert_eq!(CalendarDay::parse("notes"), None);
}

#[test]
fn a_deleted_file_goes_under_the_day() {
    assert_eq!(
        TrashBin::path_for(&path("photos/a.jpg"), &CalendarDay::from_days(20_804)),
        Some(path(".wharf-deleted/2026-12-17/photos/a.jpg"))
    );
}

#[test]
fn only_files_older_than_the_keep_days_expire() {
    let kept = path(".wharf-deleted/2026-11-17/a.txt");
    let old = path(".wharf-deleted/2026-11-16/b.txt");
    let other = path("2026-01-01/c.txt");
    let today = CalendarDay::from_days(20_804);
    assert_eq!(
        TrashBin::expired([&kept, &old, &other].into_iter(), &today, 30),
        vec![old]
    );
}
