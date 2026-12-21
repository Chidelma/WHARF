use std::fs;

use tempfile::TempDir;
use wharf_s3::{AwsFiles, BucketState, RemoteStore};
use wharf_test_server::TestServer;

fn files_with(credentials: &str, config: &str) -> (TempDir, AwsFiles) {
    let folder = TempDir::new().unwrap();
    fs::write(folder.path().join("credentials"), credentials).unwrap();
    fs::write(folder.path().join("config"), config).unwrap();
    let files = AwsFiles::in_folder(folder.path());
    (folder, files)
}

fn test_keys(profile: &str) -> String {
    TestServer::profile_text(profile, TestServer::SECRET)
}

#[test]
fn missing_files_have_no_profiles() {
    let folder = TempDir::new().unwrap();
    assert!(
        AwsFiles::in_folder(folder.path())
            .profile_names()
            .is_empty()
    );
}

#[test]
fn profiles_in_the_credentials_file_are_listed() {
    let (_folder, files) = files_with("[default]\nx = 1\n[work]\nx = 2\n", "");
    assert_eq!(files.profile_names(), vec!["default", "work"]);
}

#[test]
fn profiles_in_the_config_file_are_listed() {
    let (_folder, files) = files_with("", "[default]\nregion = x\n[profile home]\nregion = y\n");
    assert_eq!(files.profile_names(), vec!["default", "home"]);
}

#[test]
fn other_config_sections_are_not_profiles() {
    let (_folder, files) = files_with("", "[sso-session corp]\n[services local]\n");
    assert!(files.profile_names().is_empty());
}

#[test]
fn a_profile_in_both_files_is_listed_once() {
    let (_folder, files) = files_with("[home]\n", "[profile home]\n");
    assert_eq!(files.profile_names(), vec!["home"]);
}

#[test]
fn the_keys_are_never_in_the_names() {
    let (_folder, files) = files_with(&test_keys("home"), "");
    assert!(!format!("{:?}", files.profile_names()).contains(TestServer::SECRET));
}

#[test]
fn a_listed_profile_is_found() {
    let (_folder, files) = files_with("[home]\n", "");
    assert!(files.has_profile("home"));
}

#[test]
fn an_unknown_profile_is_not_found() {
    let (_folder, files) = files_with("[home]\n", "");
    assert!(!files.has_profile("work"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_with_keys_opens_the_bucket() {
    let server = TestServer::start().await;
    let (_folder, files) = files_with(&test_keys("home"), "");
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "home");
    assert_eq!(store.bucket_state().await.unwrap(), BucketState::Ready);
}

#[tokio::test(flavor = "multi_thread")]
async fn keys_in_the_config_file_open_the_bucket() {
    let server = TestServer::start().await;
    let (_folder, files) = files_with("", &test_keys("profile home"));
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "home");
    assert_eq!(store.bucket_state().await.unwrap(), BucketState::Ready);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_missing_profile_cannot_open_the_bucket() {
    let server = TestServer::start().await;
    let (_folder, files) = files_with(&test_keys("home"), "");
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "work");
    let error = store.bucket_state().await.unwrap_err().to_string();
    assert!(error.contains("work"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_credentials_file_alone_opens_the_bucket() {
    let server = TestServer::start().await;
    let folder = TempDir::new().unwrap();
    TestServer::write_profiles(folder.path(), &[("default", TestServer::SECRET)]);
    let files = AwsFiles::in_folder(folder.path());
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "default");
    assert_eq!(store.bucket_state().await.unwrap(), BucketState::Ready);
}

#[tokio::test(flavor = "multi_thread")]
async fn no_files_at_all_cannot_open_the_bucket() {
    let server = TestServer::start().await;
    let folder = TempDir::new().unwrap();
    let files = AwsFiles::in_folder(folder.path());
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "default");
    assert!(store.bucket_state().await.is_err());
}

#[test]
fn the_default_profile_region_is_read() {
    let (_folder, files) = files_with("", "[default]\nregion = eu-west-2\n");
    assert_eq!(
        files.setting("default", "region").as_deref(),
        Some("eu-west-2")
    );
}

#[test]
fn a_named_profile_setting_is_read() {
    let (_folder, files) = files_with(
        "",
        "[default]\nendpoint_url = http://one\n[profile home]\nendpoint_url = http://two\n",
    );
    assert_eq!(
        files.setting("home", "endpoint_url").as_deref(),
        Some("http://two")
    );
}

#[test]
fn a_setting_of_another_profile_is_not_taken() {
    let (_folder, files) = files_with("", "[profile home]\nregion = x\n[default]\n");
    assert_eq!(files.setting("default", "region"), None);
}

#[test]
fn a_nested_setting_is_not_taken() {
    let (_folder, files) = files_with("", "[default]\ns3 =\n  region = x\n");
    assert_eq!(files.setting("default", "region"), None);
}

#[test]
fn an_empty_setting_is_not_taken() {
    let (_folder, files) = files_with("", "[default]\nregion =\n");
    assert_eq!(files.setting("default", "region"), None);
}

#[test]
fn a_missing_config_file_has_no_settings() {
    let folder = TempDir::new().unwrap();
    assert_eq!(
        AwsFiles::in_folder(folder.path()).setting("default", "region"),
        None
    );
}

#[tokio::test]
async fn the_buckets_of_an_account_are_listed() {
    let server = TestServer::start().await;
    let (_folder, files) = files_with(&test_keys("default"), "");
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "default");
    let names: Vec<String> = store
        .account_buckets()
        .await
        .unwrap()
        .into_iter()
        .map(|bucket| bucket.name)
        .collect();
    assert_eq!(names, vec![TestServer::BUCKET]);
}

#[tokio::test]
async fn listing_with_wrong_keys_fails() {
    let server = TestServer::start().await;
    let (_folder, files) = files_with(&TestServer::profile_text("default", "wrong"), "");
    let store = RemoteStore::connect_profile(&server.settings(""), &files, "default");
    assert!(store.account_buckets().await.is_err());
}
