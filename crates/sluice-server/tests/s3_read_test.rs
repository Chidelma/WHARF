mod app_server;

use std::fs;
use std::time::{Duration, UNIX_EPOCH};

use app_server::{Answer, AppServer};
use axum::http::{Method, StatusCode};
use sluice_server::{CivilTime, DriveAccess, S3KeyCode};

fn drive() -> AppServer {
    let drive = AppServer::new("photos-drive", DriveAccess::ReadOnly);
    let root = drive.path();
    fs::create_dir_all(root.join("Photos/Beach")).unwrap();
    fs::create_dir_all(root.join("Empty")).unwrap();
    fs::create_dir(root.join(".sluice-trash")).unwrap();
    fs::write(root.join(".sluice-trash/items.jsonl"), "{}").unwrap();
    fs::write(root.join(".sluice-drive"), "id").unwrap();
    fs::create_dir(root.join(".fseventsd")).unwrap();
    fs::write(root.join(".fseventsd/log"), "log").unwrap();
    fs::write(root.join(".DS_Store"), "ds").unwrap();
    fs::write(root.join(".profile"), "keep").unwrap();
    fs::write(root.join("Photos/.abc.sluice-upload"), "part").unwrap();
    fs::write(root.join("notes.txt"), "hello world").unwrap();
    fs::write(root.join("a & b.txt"), "and").unwrap();
    fs::write(root.join("Photos/sun.jpg"), "sun").unwrap();
    fs::write(root.join("Photos/Beach/wave.jpg"), "wave").unwrap();
    fs::write(root.join("Photos-list.txt"), "list").unwrap();
    drive
}

async fn send(drive: &AppServer, method: Method, address: &str, range: Option<&str>) -> Answer {
    let headers: Vec<(&str, &str)> = range.map(|range| ("range", range)).into_iter().collect();
    drive.send(method, address, &headers, b"").await
}

async fn get(drive: &AppServer, address: &str) -> Answer {
    send(drive, Method::GET, address, None).await
}

fn values(body: &str, tag: &str) -> Vec<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    body.split(&open)
        .skip(1)
        .map(|part| part.split(&close).next().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn list_buckets_names_only_the_own_bucket() {
    let drive = drive();
    let answer = get(&drive, "/").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.headers["content-type"], "application/xml");
    assert_eq!(values(&answer.body, "Name"), vec!["photos-drive"]);
}

#[tokio::test]
async fn head_bucket_answers_ok_for_the_own_bucket() {
    let drive = drive();
    let answer = send(&drive, Method::HEAD, "/photos-drive", None).await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn another_bucket_is_denied() {
    let drive = drive();
    let answer = get(&drive, "/other?list-type=2").await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert_eq!(values(&answer.body, "Code"), vec!["AccessDenied"]);
}

#[tokio::test]
async fn bucket_location_is_empty() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive?location").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.body.contains("<LocationConstraint xmlns="));
}

#[tokio::test]
async fn list_without_delimiter_gives_every_file_in_key_order() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive?list-type=2").await;
    assert_eq!(
        values(&answer.body, "Key"),
        vec![
            ".profile",
            "Photos-list.txt",
            "Photos/Beach/wave.jpg",
            "Photos/sun.jpg",
            "a &amp; b.txt",
            "notes.txt"
        ]
    );
    assert_eq!(values(&answer.body, "KeyCount"), vec!["6"]);
    assert_eq!(values(&answer.body, "IsTruncated"), vec!["false"]);
}

#[tokio::test]
async fn list_with_delimiter_rolls_folders_into_prefixes() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive?list-type=2&delimiter=%2F").await;
    assert_eq!(
        values(&answer.body, "Key"),
        vec![".profile", "Photos-list.txt", "a &amp; b.txt", "notes.txt"]
    );
    assert_eq!(
        values(&answer.body, "Prefix"),
        vec!["", "Empty/", "Photos/"]
    );
}

#[tokio::test]
async fn list_with_folder_prefix_shows_that_folder() {
    let drive = drive();
    let answer = get(
        &drive,
        "/photos-drive?list-type=2&delimiter=%2F&prefix=Photos%2F",
    )
    .await;
    assert_eq!(values(&answer.body, "Key"), vec!["Photos/sun.jpg"]);
    assert_eq!(
        values(&answer.body, "Prefix"),
        vec!["Photos/", "Photos/Beach/"]
    );
}

#[tokio::test]
async fn list_with_partial_prefix_matches_name_starts() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive?list-type=2&prefix=Photos%2Fs").await;
    assert_eq!(values(&answer.body, "Key"), vec!["Photos/sun.jpg"]);
}

#[tokio::test]
async fn list_never_shows_own_files() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive?list-type=2&prefix=.sluice").await;
    assert_eq!(values(&answer.body, "KeyCount"), vec!["0"]);
}

#[tokio::test]
async fn list_pages_with_continuation_token() {
    let drive = drive();
    let first = get(&drive, "/photos-drive?list-type=2&max-keys=2").await;
    assert_eq!(
        values(&first.body, "Key"),
        vec![".profile", "Photos-list.txt"]
    );
    assert_eq!(values(&first.body, "IsTruncated"), vec!["true"]);
    let token = values(&first.body, "NextContinuationToken").remove(0);
    let address = format!("/photos-drive?list-type=2&max-keys=2&continuation-token={token}");
    let second = get(&drive, &address).await;
    assert_eq!(
        values(&second.body, "Key"),
        vec!["Photos/Beach/wave.jpg", "Photos/sun.jpg"]
    );
}

#[tokio::test]
async fn list_version_one_pages_with_marker() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive?marker=Photos%2Fsun.jpg").await;
    assert_eq!(
        values(&answer.body, "Key"),
        vec!["a &amp; b.txt", "notes.txt"]
    );
    assert_eq!(values(&answer.body, "Marker"), vec!["Photos/sun.jpg"]);
}

#[tokio::test]
async fn list_start_after_skips_earlier_keys() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive?list-type=2&start-after=a").await;
    assert_eq!(
        values(&answer.body, "Key"),
        vec!["a &amp; b.txt", "notes.txt"]
    );
}

#[tokio::test]
async fn list_url_encoding_codes_keys() {
    let drive = drive();
    let answer = get(
        &drive,
        "/photos-drive?list-type=2&encoding-type=url&prefix=a",
    )
    .await;
    assert_eq!(values(&answer.body, "Key"), vec!["a%20%26%20b.txt"]);
}

#[tokio::test]
async fn list_with_other_delimiter_is_not_implemented() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive?list-type=2&delimiter=-").await;
    assert_eq!(answer.status, StatusCode::NOT_IMPLEMENTED);
}

#[tokio::test]
async fn list_with_bad_token_is_invalid() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive?list-type=2&continuation-token=zz").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn get_object_returns_the_file() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive/Photos/Beach/wave.jpg").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.body, "wave");
    assert_eq!(answer.headers["content-type"], "image/jpeg");
    assert!(answer.headers["etag"].to_str().unwrap().ends_with("-1\""));
}

#[tokio::test]
async fn get_object_with_spaces_in_key() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive/a%20%26%20b.txt").await;
    assert_eq!(answer.body, "and");
}

#[tokio::test]
async fn get_object_reads_a_range() {
    let drive = drive();
    let answer = send(
        &drive,
        Method::GET,
        "/photos-drive/notes.txt",
        Some("bytes=6-10"),
    )
    .await;
    assert_eq!(answer.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(answer.body, "world");
}

#[tokio::test]
async fn head_object_gives_size_and_etag() {
    let drive = drive();
    let answer = send(&drive, Method::HEAD, "/photos-drive/notes.txt", None).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.headers["content-length"], "11");
    assert!(answer.headers.contains_key("etag"));
    assert!(answer.headers.contains_key("last-modified"));
}

#[tokio::test]
async fn missing_object_is_no_such_key() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive/nothing.txt").await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    assert_eq!(values(&answer.body, "Code"), vec!["NoSuchKey"]);
}

#[tokio::test]
async fn folder_key_is_no_such_key() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive/Photos").await;
    assert_eq!(values(&answer.body, "Code"), vec!["NoSuchKey"]);
}

#[tokio::test]
async fn own_files_are_hidden_from_get() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive/.sluice-drive").await;
    assert_eq!(values(&answer.body, "Code"), vec!["NoSuchKey"]);
}

#[tokio::test]
async fn system_files_are_hidden_from_get() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive/.fseventsd/log").await;
    assert_eq!(values(&answer.body, "Code"), vec!["NoSuchKey"]);
}

#[tokio::test]
async fn system_folders_are_hidden_from_lists() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive?list-type=2&prefix=.").await;
    assert_eq!(values(&answer.body, "Key"), vec![".profile"]);
}

#[tokio::test]
async fn keys_cannot_leave_the_drive() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive/Photos/../../../../etc/passwd").await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn writes_to_a_read_only_drive_are_denied() {
    let drive = drive();
    let answer = send(&drive, Method::PUT, "/photos-drive/new.txt", None).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn object_tagging_is_an_empty_tag_set() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive/notes.txt?tagging").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.body.contains("<TagSet></TagSet>"));
}

#[tokio::test]
async fn object_acl_is_not_implemented() {
    let drive = drive();
    let answer = get(&drive, "/photos-drive/notes.txt?acl").await;
    assert_eq!(answer.status, StatusCode::NOT_IMPLEMENTED);
}

#[test]
fn civil_time_writes_iso_dates() {
    let time = UNIX_EPOCH + Duration::from_secs(1_766_102_400 + 3_661);
    assert_eq!(CivilTime::of(time).iso(), "2025-12-19T01:01:01.000Z");
}

#[test]
fn civil_time_handles_leap_days() {
    let time = UNIX_EPOCH + Duration::from_secs(951_782_400);
    assert_eq!(CivilTime::of(time).iso(), "2000-02-29T00:00:00.000Z");
}

#[test]
fn key_code_tokens_round_trip() {
    let token = S3KeyCode::token("Photos/sun é.jpg");
    assert_eq!(S3KeyCode::key_of_token(&token).unwrap(), "Photos/sun é.jpg");
}

#[test]
fn civil_time_reads_the_time_of_a_request() {
    let time = CivilTime::parse_compact("20251219T010101Z").unwrap();
    assert_eq!(time.seconds(), 1_766_102_400 + 3_661);
}

#[test]
fn civil_time_reads_a_leap_day() {
    let time = CivilTime::parse_compact("20000229T000000Z").unwrap();
    assert_eq!(time.seconds(), 951_782_400);
}

#[test]
fn civil_time_refuses_a_wrong_month() {
    assert!(CivilTime::parse_compact("20251319T010101Z").is_none());
}

#[test]
fn civil_time_refuses_letters_that_are_not_ascii() {
    assert!(CivilTime::parse_compact("2025é19T010101Z").is_none());
}
