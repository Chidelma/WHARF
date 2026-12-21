use wharf_files::ItemName;

#[test]
fn plain_name_is_allowed() {
    assert!(ItemName::check("Holiday photos").is_ok());
}

#[test]
fn slash_is_refused() {
    assert!(ItemName::check("a/b").is_err());
}

#[test]
fn backslash_is_refused() {
    assert!(ItemName::check("a\\b").is_err());
}

#[test]
fn parent_step_is_refused() {
    assert!(ItemName::check("..").is_err());
}

#[test]
fn empty_name_is_refused() {
    assert!(ItemName::check("").is_err());
}

#[test]
fn trash_folder_name_is_refused() {
    assert!(ItemName::check(".wharf-trash").is_err());
}

#[test]
fn drive_id_name_is_refused() {
    assert!(ItemName::check(".wharf-drive").is_err());
}

#[test]
fn very_long_name_is_refused() {
    assert!(ItemName::check(&"a".repeat(256)).is_err());
}

#[test]
fn own_names_are_known() {
    assert!(ItemName::is_own(".wharf-trash"));
}

#[test]
fn user_dot_file_is_not_own() {
    assert!(!ItemName::is_own(".profile"));
}

#[test]
fn volume_system_folders_are_system() {
    assert!(ItemName::is_system(".fseventsd"));
    assert!(ItemName::is_system("System Volume Information"));
}

#[test]
fn normal_dot_files_are_not_system() {
    assert!(!ItemName::is_system(".profile"));
}

#[test]
fn apps_see_neither_own_nor_system_names() {
    assert!(ItemName::is_hidden_from_apps(".wharf-trash"));
    assert!(ItemName::is_hidden_from_apps("$RECYCLE.BIN"));
    assert!(!ItemName::is_hidden_from_apps(".git"));
}
