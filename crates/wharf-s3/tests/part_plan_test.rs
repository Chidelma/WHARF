use wharf_s3::{FilePart, PartPlan};

#[test]
fn a_file_splits_into_equal_parts_and_a_rest() {
    assert_eq!(
        PartPlan::for_file(25, 10),
        vec![
            FilePart {
                number: 1,
                offset: 0,
                length: 10
            },
            FilePart {
                number: 2,
                offset: 10,
                length: 10
            },
            FilePart {
                number: 3,
                offset: 20,
                length: 5
            },
        ]
    );
}

#[test]
fn an_exact_multiple_has_no_short_part() {
    assert_eq!(PartPlan::for_file(20, 10).len(), 2);
}

#[test]
fn a_huge_file_never_needs_more_than_the_maximum_parts() {
    let plan = PartPlan::for_file(1_000_000_000_000, 16 * 1024 * 1024);
    assert!(plan.len() as u64 <= PartPlan::MAXIMUM_PARTS);
    assert_eq!(
        plan.iter().map(|part| part.length).sum::<u64>(),
        1_000_000_000_000
    );
}
