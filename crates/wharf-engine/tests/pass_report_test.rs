use wharf_core::RelativePath;
use wharf_engine::{ChangeKind, PassReport, RecordEffect, StepKind, StepResult};

fn uploaded(number: usize) -> StepResult {
    StepResult {
        path: RelativePath::parse(&format!("file-{number}.txt")).unwrap(),
        kind: StepKind::Uploaded,
        effect: RecordEffect::Keep,
    }
}

fn report_with_uploads(count: usize) -> PassReport {
    let mut report = PassReport::default();
    (0..count)
        .map(uploaded)
        .for_each(|result| report.add(result));
    report
}

#[test]
fn only_the_newest_changes_are_kept() {
    let report = report_with_uploads(PassReport::RECENT_CHANGES + 10);
    assert_eq!(report.changes.len(), PassReport::RECENT_CHANGES);
    assert_eq!(report.changes.front().unwrap().path, "file-10.txt");
    assert_eq!(
        report.changes.back().unwrap().path,
        format!("file-{}.txt", PassReport::RECENT_CHANGES + 9)
    );
    assert_eq!(report.uploaded, PassReport::RECENT_CHANGES + 10);
}

#[test]
fn a_failed_file_is_a_change_but_a_matched_file_is_not() {
    let mut report = PassReport::default();
    report.add(StepResult {
        path: RelativePath::parse("a.txt").unwrap(),
        kind: StepKind::Failed("no room".to_string()),
        effect: RecordEffect::Keep,
    });
    report.add(StepResult {
        path: RelativePath::parse("b.txt").unwrap(),
        kind: StepKind::Matched,
        effect: RecordEffect::Keep,
    });
    assert_eq!(report.changes.len(), 1);
    assert_eq!(
        report.changes[0].kind,
        ChangeKind::Failed("no room".to_string())
    );
}
