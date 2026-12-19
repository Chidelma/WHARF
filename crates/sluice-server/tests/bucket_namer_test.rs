use std::path::PathBuf;

use sluice_server::{BucketName, BucketNamer, DriveAccess, SharedDrive};

fn taken(names: &[&str]) -> Vec<SharedDrive> {
    names
        .iter()
        .map(|name| SharedDrive {
            path: PathBuf::from("/Volumes").join(name),
            bucket: name.to_string(),
            access: DriveAccess::ReadOnly,
        })
        .collect()
}

#[test]
fn spaces_and_capitals_become_bucket_letters() {
    assert_eq!(BucketNamer::free_name("Macintosh HD", &[]), "macintosh-hd");
}

#[test]
fn signs_at_the_ends_are_left_out() {
    assert_eq!(BucketNamer::free_name("(My Photos 2)", &[]), "my-photos-2");
}

#[test]
fn a_short_name_is_filled() {
    assert_eq!(BucketNamer::free_name("D", &[]), "d00");
}

#[test]
fn a_name_without_usable_letters_gets_a_plain_name() {
    assert_eq!(BucketNamer::free_name("写真", &[]), "drive");
}

#[test]
fn a_taken_name_gets_a_number() {
    assert_eq!(
        BucketNamer::free_name("Photos", &taken(&["photos", "photos-2"])),
        "photos-3"
    );
}

#[test]
fn a_long_name_stays_a_valid_bucket_name() {
    let name = BucketNamer::free_name(&"long name ".repeat(20), &[]);
    assert!(BucketName::check(&name).is_ok());
}
