use wharf_local::SystemFlags;

#[test]
fn an_ordinary_file_or_folder_is_kept() {
    assert!(!SystemFlags::skips(0));
    assert!(!SystemFlags::skips(SystemFlags::FOLDER));
    assert!(!SystemFlags::skips(SystemFlags::HIDDEN));
}

#[test]
fn temporary_files_and_devices_are_skipped() {
    assert!(SystemFlags::skips(SystemFlags::TEMPORARY));
    assert!(SystemFlags::skips(SystemFlags::DEVICE));
}

#[test]
fn a_system_file_is_skipped_but_not_a_plain_system_folder() {
    assert!(SystemFlags::skips(SystemFlags::SYSTEM));
    assert!(!SystemFlags::skips(
        SystemFlags::SYSTEM | SystemFlags::FOLDER
    ));
}

#[test]
fn a_hidden_system_folder_is_skipped() {
    assert!(SystemFlags::skips(
        SystemFlags::SYSTEM | SystemFlags::HIDDEN | SystemFlags::FOLDER
    ));
}
