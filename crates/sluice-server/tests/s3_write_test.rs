mod app_server;

use std::fs;
use std::path::Path;

use app_server::{Answer, AppServer};
use axum::http::{Method, StatusCode};
use sluice_server::{AwsChunkedReader, DriveAccess};

struct Drives {
    writable: AppServer,
    read_only: AppServer,
}

const HELLO_MD5: &str = "\"5d41402abc4b2a76b9719d911017c592\"";

fn drives() -> Drives {
    let writable = AppServer::new("work", DriveAccess::ReadWrite);
    fs::create_dir(writable.path().join("Photos")).unwrap();
    fs::write(writable.path().join("Photos/sun.jpg"), "sun").unwrap();
    fs::write(writable.path().join("notes.txt"), "old notes").unwrap();
    let read_only = AppServer::new("kept", DriveAccess::ReadOnly);
    fs::write(read_only.path().join("kept.txt"), "kept").unwrap();
    Drives {
        writable,
        read_only,
    }
}

async fn send(
    drives: &Drives,
    method: Method,
    address: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> Answer {
    let server = match address.starts_with("/kept") {
        true => &drives.read_only,
        false => &drives.writable,
    };
    server.send(method, address, headers, body).await
}

async fn put(drives: &Drives, address: &str, body: &[u8]) -> Answer {
    send(drives, Method::PUT, address, &[], body).await
}

fn values(body: &str, tag: &str) -> Vec<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    body.split(&open)
        .skip(1)
        .map(|part| part.split(&close).next().unwrap().to_string())
        .collect()
}

fn work_files(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(root)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".sluice-upload"))
        .collect();
    found.sort();
    found
}

async fn start_upload(drives: &Drives, key: &str) -> String {
    let answer = send(
        drives,
        Method::POST,
        &format!("/work/{key}?uploads"),
        &[],
        b"",
    )
    .await;
    values(&answer.body, "UploadId").remove(0)
}

fn complete_xml(parts: &[(u32, &str)]) -> String {
    let parts: String = parts
        .iter()
        .map(|(number, etag)| {
            format!("<Part><PartNumber>{number}</PartNumber><ETag>{etag}</ETag></Part>")
        })
        .collect();
    format!(
        "<CompleteMultipartUpload xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\">{parts}</CompleteMultipartUpload>"
    )
}

#[tokio::test]
async fn put_object_saves_the_file_with_md5_etag() {
    let drives = drives();
    let answer = put(&drives, "/work/hello.txt", b"hello").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.headers["etag"], HELLO_MD5);
    assert_eq!(
        fs::read_to_string(drives.writable.path().join("hello.txt")).unwrap(),
        "hello"
    );
}

#[tokio::test]
async fn head_after_put_gives_the_same_etag_and_metadata() {
    let drives = drives();
    let headers = [("x-amz-meta-mtime", "1734567890.5")];
    send(&drives, Method::PUT, "/work/hello.txt", &headers, b"hello").await;
    let answer = send(&drives, Method::HEAD, "/work/hello.txt", &[], b"").await;
    assert_eq!(answer.headers["etag"], HELLO_MD5);
    assert_eq!(answer.headers["x-amz-meta-mtime"], "1734567890.5");
}

#[tokio::test]
async fn list_after_put_gives_the_md5_etag() {
    let drives = drives();
    put(&drives, "/work/hello.txt", b"hello").await;
    let answer = send(
        &drives,
        Method::GET,
        "/work?list-type=2&prefix=hello",
        &[],
        b"",
    )
    .await;
    assert_eq!(
        values(&answer.body, "ETag"),
        vec!["&quot;5d41402abc4b2a76b9719d911017c592&quot;"]
    );
}

#[tokio::test]
async fn put_makes_missing_folders() {
    let drives = drives();
    put(&drives, "/work/a/b/c.txt", b"deep").await;
    assert_eq!(
        fs::read_to_string(drives.writable.path().join("a/b/c.txt")).unwrap(),
        "deep"
    );
}

#[tokio::test]
async fn put_over_a_file_replaces_it() {
    let drives = drives();
    put(&drives, "/work/notes.txt", b"new notes").await;
    assert_eq!(
        fs::read_to_string(drives.writable.path().join("notes.txt")).unwrap(),
        "new notes"
    );
    assert!(!drives.writable.path().join(".sluice-trash").exists());
}

#[tokio::test]
async fn put_on_a_read_only_drive_is_denied() {
    let drives = drives();
    let answer = put(&drives, "/kept/new.txt", b"no").await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert!(!drives.read_only.path().join("new.txt").exists());
}

#[tokio::test]
async fn put_with_wrong_content_md5_keeps_nothing() {
    let drives = drives();
    let headers = [("content-md5", "AAAAAAAAAAAAAAAAAAAAAA==")];
    let answer = send(&drives, Method::PUT, "/work/bad.txt", &headers, b"hello").await;
    assert_eq!(values(&answer.body, "Code"), vec!["BadDigest"]);
    assert!(!drives.writable.path().join("bad.txt").exists());
    assert!(work_files(drives.writable.path()).is_empty());
}

#[tokio::test]
async fn put_with_right_content_md5_is_saved() {
    let drives = drives();
    let headers = [("content-md5", "XUFAKrxLKna5cZ2REBfFkg==")];
    let answer = send(&drives, Method::PUT, "/work/good.txt", &headers, b"hello").await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn put_reads_aws_chunked_bodies() {
    let drives = drives();
    let headers = [
        ("x-amz-content-sha256", "STREAMING-UNSIGNED-PAYLOAD-TRAILER"),
        ("content-encoding", "aws-chunked"),
        ("x-amz-decoded-content-length", "5"),
        ("x-amz-trailer", "x-amz-checksum-crc32"),
    ];
    let body = b"3\r\nhel\r\n2\r\nlo\r\n0\r\nx-amz-checksum-crc32:NhCmhg==\r\n\r\n";
    let answer = send(&drives, Method::PUT, "/work/chunked.txt", &headers, body).await;
    assert_eq!(answer.headers["etag"], HELLO_MD5);
    assert_eq!(
        fs::read_to_string(drives.writable.path().join("chunked.txt")).unwrap(),
        "hello"
    );
}

#[tokio::test]
async fn put_with_short_chunked_body_is_incomplete() {
    let drives = drives();
    let headers = [
        ("x-amz-content-sha256", "STREAMING-UNSIGNED-PAYLOAD-TRAILER"),
        ("x-amz-decoded-content-length", "9"),
    ];
    let answer = send(
        &drives,
        Method::PUT,
        "/work/short.txt",
        &headers,
        b"3\r\nhel\r\n0\r\n\r\n",
    )
    .await;
    assert_eq!(values(&answer.body, "Code"), vec!["IncompleteBody"]);
    assert!(work_files(drives.writable.path()).is_empty());
}

#[tokio::test]
async fn put_under_a_file_is_a_name_in_use() {
    let drives = drives();
    let answer = put(&drives, "/work/notes.txt/inside.txt", b"x").await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn put_on_a_folder_name_is_a_name_in_use() {
    let drives = drives();
    let answer = put(&drives, "/work/Photos", b"x").await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    assert!(drives.writable.path().join("Photos/sun.jpg").exists());
}

#[tokio::test]
async fn put_folder_key_makes_a_folder() {
    let drives = drives();
    let answer = put(&drives, "/work/New%20Folder/", b"").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(drives.writable.path().join("New Folder").is_dir());
}

#[tokio::test]
async fn put_into_own_folders_is_refused() {
    let drives = drives();
    let answer = put(&drives, "/work/.sluice-trash/x.txt", b"x").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn delete_object_removes_the_file() {
    let drives = drives();
    let answer = send(&drives, Method::DELETE, "/work/notes.txt", &[], b"").await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    assert!(!drives.writable.path().join("notes.txt").exists());
    assert!(!drives.writable.path().join(".sluice-trash").exists());
}

#[tokio::test]
async fn delete_missing_object_is_fine() {
    let drives = drives();
    let answer = send(&drives, Method::DELETE, "/work/nothing.txt", &[], b"").await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn delete_on_read_only_drive_is_denied() {
    let drives = drives();
    let answer = send(&drives, Method::DELETE, "/kept/kept.txt", &[], b"").await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn delete_objects_reports_each_key() {
    let drives = drives();
    let body = "<Delete><Object><Key>notes.txt</Key></Object><Object><Key>Photos/sun.jpg</Key></Object></Delete>";
    let answer = send(&drives, Method::POST, "/work?delete", &[], body.as_bytes()).await;
    assert_eq!(
        values(&answer.body, "Key"),
        vec!["notes.txt", "Photos/sun.jpg"]
    );
    assert!(!drives.writable.path().join("Photos").exists());
}

#[tokio::test]
async fn delete_objects_quiet_lists_nothing() {
    let drives = drives();
    let body = "<Delete><Quiet>true</Quiet><Object><Key>notes.txt</Key></Object></Delete>";
    let answer = send(&drives, Method::POST, "/work?delete", &[], body.as_bytes()).await;
    assert!(values(&answer.body, "Key").is_empty());
}

#[tokio::test]
async fn delete_objects_with_bad_xml_is_malformed() {
    let drives = drives();
    let answer = send(
        &drives,
        Method::POST,
        "/work?delete",
        &[],
        b"<Delete><Object>",
    )
    .await;
    assert_eq!(values(&answer.body, "Code"), vec!["MalformedXML"]);
}

#[tokio::test]
async fn delete_empty_folder_key_removes_the_folder() {
    let drives = drives();
    fs::create_dir(drives.writable.path().join("Empty")).unwrap();
    send(&drives, Method::DELETE, "/work/Empty/", &[], b"").await;
    assert!(!drives.writable.path().join("Empty").exists());
}

#[tokio::test]
async fn copy_object_copies_content_and_metadata() {
    let drives = drives();
    send(
        &drives,
        Method::PUT,
        "/work/hello.txt",
        &[("x-amz-meta-color", "blue")],
        b"hello",
    )
    .await;
    let headers = [("x-amz-copy-source", "/work/hello.txt")];
    let answer = send(&drives, Method::PUT, "/work/copy/hello.txt", &headers, b"").await;
    assert_eq!(
        values(&answer.body, "ETag"),
        vec!["&quot;5d41402abc4b2a76b9719d911017c592&quot;"]
    );
    let head = send(&drives, Method::HEAD, "/work/copy/hello.txt", &[], b"").await;
    assert_eq!(head.headers["x-amz-meta-color"], "blue");
}

#[tokio::test]
async fn copy_object_from_another_bucket_is_denied() {
    let drives = drives();
    let headers = [("x-amz-copy-source", "kept/kept.txt")];
    let answer = send(&drives, Method::PUT, "/work/from-kept.txt", &headers, b"").await;
    assert_eq!(answer.code(), "AccessDenied");
}

#[tokio::test]
async fn copy_object_to_itself_with_replace_changes_metadata() {
    let drives = drives();
    put(&drives, "/work/hello.txt", b"hello").await;
    let headers = [
        ("x-amz-copy-source", "/work/hello.txt"),
        ("x-amz-metadata-directive", "REPLACE"),
        ("x-amz-meta-mtime", "42"),
    ];
    send(&drives, Method::PUT, "/work/hello.txt", &headers, b"").await;
    let head = send(&drives, Method::HEAD, "/work/hello.txt", &[], b"").await;
    assert_eq!(head.headers["x-amz-meta-mtime"], "42");
    assert_eq!(head.headers["etag"], HELLO_MD5);
}

#[tokio::test]
async fn copy_object_to_itself_without_replace_is_refused() {
    let drives = drives();
    let headers = [("x-amz-copy-source", "/work/notes.txt")];
    let answer = send(&drives, Method::PUT, "/work/notes.txt", &headers, b"").await;
    assert_eq!(values(&answer.body, "Code"), vec!["InvalidRequest"]);
}

#[tokio::test]
async fn copy_of_missing_source_is_no_such_key() {
    let drives = drives();
    let headers = [("x-amz-copy-source", "/work/none.txt")];
    let answer = send(&drives, Method::PUT, "/work/to.txt", &headers, b"").await;
    assert_eq!(values(&answer.body, "Code"), vec!["NoSuchKey"]);
}

#[tokio::test]
async fn multipart_upload_joins_parts_in_order() {
    let drives = drives();
    let id = start_upload(&drives, "big/file.bin").await;
    let first = put(
        &drives,
        &format!("/work/big/file.bin?partNumber=1&uploadId={id}"),
        b"hel",
    )
    .await;
    let second = put(
        &drives,
        &format!("/work/big/file.bin?partNumber=2&uploadId={id}"),
        b"lo",
    )
    .await;
    let first_etag = first.headers["etag"].to_str().unwrap().to_string();
    let second_etag = second.headers["etag"].to_str().unwrap().to_string();
    let body = complete_xml(&[(1, &first_etag), (2, &second_etag)]);
    let answer = send(
        &drives,
        Method::POST,
        &format!("/work/big/file.bin?uploadId={id}"),
        &[],
        body.as_bytes(),
    )
    .await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(values(&answer.body, "ETag")[0].ends_with("-2&quot;"));
    assert_eq!(
        fs::read_to_string(drives.writable.path().join("big/file.bin")).unwrap(),
        "hello"
    );
}

#[tokio::test]
async fn multipart_upload_keeps_metadata_from_the_start() {
    let drives = drives();
    let start = send(
        &drives,
        Method::POST,
        "/work/m.bin?uploads",
        &[("x-amz-meta-md5chksum", "abc")],
        b"",
    )
    .await;
    let id = values(&start.body, "UploadId").remove(0);
    let part = put(
        &drives,
        &format!("/work/m.bin?partNumber=1&uploadId={id}"),
        b"data",
    )
    .await;
    let etag = part.headers["etag"].to_str().unwrap().to_string();
    let body = complete_xml(&[(1, &etag)]);
    send(
        &drives,
        Method::POST,
        &format!("/work/m.bin?uploadId={id}"),
        &[],
        body.as_bytes(),
    )
    .await;
    let head = send(&drives, Method::HEAD, "/work/m.bin", &[], b"").await;
    assert_eq!(head.headers["x-amz-meta-md5chksum"], "abc");
}

#[tokio::test]
async fn multipart_with_a_wrong_etag_is_an_invalid_part() {
    let drives = drives();
    let id = start_upload(&drives, "file.bin").await;
    put(
        &drives,
        &format!("/work/file.bin?partNumber=1&uploadId={id}"),
        b"hel",
    )
    .await;
    let body = complete_xml(&[(1, "\"00000000000000000000000000000000\"")]);
    let answer = send(
        &drives,
        Method::POST,
        &format!("/work/file.bin?uploadId={id}"),
        &[],
        body.as_bytes(),
    )
    .await;
    assert_eq!(values(&answer.body, "Code"), vec!["InvalidPart"]);
}

#[tokio::test]
async fn multipart_with_parts_out_of_order_is_refused() {
    let drives = drives();
    let id = start_upload(&drives, "file.bin").await;
    let body = complete_xml(&[(2, "\"a\""), (1, "\"b\"")]);
    let answer = send(
        &drives,
        Method::POST,
        &format!("/work/file.bin?uploadId={id}"),
        &[],
        body.as_bytes(),
    )
    .await;
    assert_eq!(values(&answer.body, "Code"), vec!["InvalidPartOrder"]);
}

#[tokio::test]
async fn aborted_upload_is_gone() {
    let drives = drives();
    let id = start_upload(&drives, "file.bin").await;
    let aborted = send(
        &drives,
        Method::DELETE,
        &format!("/work/file.bin?uploadId={id}"),
        &[],
        b"",
    )
    .await;
    assert_eq!(aborted.status, StatusCode::NO_CONTENT);
    let answer = put(
        &drives,
        &format!("/work/file.bin?partNumber=1&uploadId={id}"),
        b"x",
    )
    .await;
    assert_eq!(values(&answer.body, "Code"), vec!["NoSuchUpload"]);
}

#[tokio::test]
async fn unknown_upload_id_is_no_such_upload() {
    let drives = drives();
    let answer = put(
        &drives,
        "/work/file.bin?partNumber=1&uploadId=../../etc",
        b"x",
    )
    .await;
    assert_eq!(values(&answer.body, "Code"), vec!["NoSuchUpload"]);
}

#[tokio::test]
async fn upload_id_of_another_key_is_no_such_upload() {
    let drives = drives();
    let id = start_upload(&drives, "one.bin").await;
    let answer = put(
        &drives,
        &format!("/work/two.bin?partNumber=1&uploadId={id}"),
        b"x",
    )
    .await;
    assert_eq!(values(&answer.body, "Code"), vec!["NoSuchUpload"]);
}

#[tokio::test]
async fn upload_part_copy_reads_a_range() {
    let drives = drives();
    let id = start_upload(&drives, "part-copy.txt").await;
    let headers = [
        ("x-amz-copy-source", "/work/notes.txt"),
        ("x-amz-copy-source-range", "bytes=4-8"),
    ];
    let copied = send(
        &drives,
        Method::PUT,
        &format!("/work/part-copy.txt?partNumber=1&uploadId={id}"),
        &headers,
        b"",
    )
    .await;
    let etag = values(&copied.body, "ETag")
        .remove(0)
        .replace("&quot;", "\"");
    let body = complete_xml(&[(1, &etag)]);
    send(
        &drives,
        Method::POST,
        &format!("/work/part-copy.txt?uploadId={id}"),
        &[],
        body.as_bytes(),
    )
    .await;
    assert_eq!(
        fs::read_to_string(drives.writable.path().join("part-copy.txt")).unwrap(),
        "notes"
    );
}

#[tokio::test]
async fn uploads_in_progress_are_hidden_from_lists() {
    let drives = drives();
    start_upload(&drives, "file.bin").await;
    let answer = send(&drives, Method::GET, "/work?list-type=2", &[], b"").await;
    assert_eq!(
        values(&answer.body, "Key"),
        vec!["Photos/sun.jpg", "notes.txt"]
    );
}

#[tokio::test]
async fn put_bucket_for_the_own_bucket_is_already_owned() {
    let drives = drives();
    let answer = put(&drives, "/work", b"").await;
    assert_eq!(
        values(&answer.body, "Code"),
        vec!["BucketAlreadyOwnedByYou"]
    );
}

#[tokio::test]
async fn put_bucket_for_a_new_name_is_denied() {
    let drives = drives();
    let answer = put(&drives, "/brand-new", b"").await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[test]
fn chunked_reader_skips_chunk_signatures() {
    let mut reader = AwsChunkedReader::new(None);
    let mut out = Vec::new();
    reader
        .push(
            b"5;chunk-signature=abc\r\nhello\r\n0;chunk-signature=def\r\n\r\n",
            &mut out,
        )
        .unwrap();
    assert_eq!(out, b"hello");
    assert!(reader.finish().is_ok());
}

#[test]
fn chunked_reader_accepts_input_split_anywhere() {
    let mut reader = AwsChunkedReader::new(None);
    let mut out = Vec::new();
    let whole = b"5\r\nhello\r\n0\r\n\r\n";
    whole
        .iter()
        .for_each(|byte| reader.push(&[*byte], &mut out).unwrap());
    assert_eq!(out, b"hello");
    assert!(reader.finish().is_ok());
}

#[test]
fn chunked_reader_refuses_a_bad_size() {
    let mut reader = AwsChunkedReader::new(None);
    let mut out = Vec::new();
    assert!(reader.push(b"zz\r\n", &mut out).is_err());
}

#[test]
fn chunked_reader_without_end_is_incomplete() {
    let mut reader = AwsChunkedReader::new(None);
    let mut out = Vec::new();
    reader.push(b"5\r\nhello\r\n", &mut out).unwrap();
    assert!(reader.finish().is_err());
}

#[test]
fn a_full_drive_is_its_own_error() {
    let error = sluice_server::S3Error::from(std::io::Error::from(std::io::ErrorKind::StorageFull));
    assert_eq!(error.code(), "XSluiceDriveFull");
}

#[tokio::test]
async fn multipart_upload_leaves_no_part_files() {
    let drives = drives();
    let id = start_upload(&drives, "file.bin").await;
    let first = put(
        &drives,
        &format!("/work/file.bin?partNumber=1&uploadId={id}"),
        b"a",
    )
    .await;
    let second = put(
        &drives,
        &format!("/work/file.bin?partNumber=2&uploadId={id}"),
        b"b",
    )
    .await;
    let body = complete_xml(&[
        (1, first.headers["etag"].to_str().unwrap()),
        (2, second.headers["etag"].to_str().unwrap()),
    ]);
    send(
        &drives,
        Method::POST,
        &format!("/work/file.bin?uploadId={id}"),
        &[],
        body.as_bytes(),
    )
    .await;
    let left = fs::read_dir(drives.writable.path().join(".sluice/multipart"))
        .unwrap()
        .count();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn put_keeps_the_headers_for_the_content() {
    let drives = drives();
    let headers = [
        ("content-type", "application/x-report"),
        ("cache-control", "max-age=60"),
        ("content-disposition", "attachment"),
        ("content-encoding", "aws-chunked, gzip"),
        ("x-amz-content-sha256", "STREAMING-UNSIGNED-PAYLOAD-TRAILER"),
        ("x-amz-decoded-content-length", "0"),
    ];
    send(&drives, Method::PUT, "/work/r.txt", &headers, b"0\r\n\r\n").await;
    let head = send(&drives, Method::HEAD, "/work/r.txt", &[], b"").await;
    assert_eq!(head.headers["content-type"], "application/x-report");
    assert_eq!(head.headers["cache-control"], "max-age=60");
    assert_eq!(head.headers["content-disposition"], "attachment");
    assert_eq!(head.headers["content-encoding"], "gzip");
}

#[tokio::test]
async fn get_can_ask_for_another_content_type() {
    let drives = drives();
    let address = "/work/notes.txt?response-content-type=text%2Fcsv";
    let answer = send(&drives, Method::GET, address, &[], b"").await;
    assert_eq!(answer.headers["content-type"], "text/csv");
}

#[tokio::test]
async fn a_put_with_a_condition_is_not_implemented() {
    let drives = drives();
    let headers = [("if-none-match", "*")];
    let answer = send(&drives, Method::PUT, "/work/notes.txt", &headers, b"x").await;
    assert_eq!(answer.status, StatusCode::NOT_IMPLEMENTED);
}

#[tokio::test]
async fn an_old_unfinished_upload_goes_when_a_new_one_starts() {
    let drives = drives();
    let id = start_upload(&drives, "old.bin").await;
    let folder = drives.writable.path().join(".sluice/multipart");
    let info = folder.join(&id).join("upload.json");
    let mut old: serde_json::Value = serde_json::from_slice(&fs::read(&info).unwrap()).unwrap();
    old["started"] = serde_json::json!(1);
    fs::write(&info, old.to_string()).unwrap();
    start_upload(&drives, "new.bin").await;
    assert!(!folder.join(&id).exists());
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
}

#[tokio::test]
async fn a_folder_goes_with_its_last_object() {
    let drives = drives();
    put(&drives, "/work/a/b/c.txt", b"deep").await;
    send(&drives, Method::DELETE, "/work/a/b/c.txt", &[], b"").await;
    assert!(!drives.writable.path().join("a").exists());
    assert!(drives.writable.path().join("Photos/sun.jpg").exists());
}
