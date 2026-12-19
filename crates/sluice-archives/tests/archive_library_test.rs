use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use sevenz_rust2::{ArchiveEntry, ArchiveWriter};
use sluice_archives::{ArchiveError, ArchiveLibrary, TreeEntry};
use tempfile::TempDir;
use zip::write::{FullFileOptions, SimpleFileOptions};
use zip::{DateTime, ZipWriter};

const NOTES: &str = "hello from inside";
const PHOTO: &str = "photo bytes";
const CHANGED: u64 = 1_700_000_000;

fn options() -> SimpleFileOptions {
    SimpleFileOptions::default()
        .last_modified_time(DateTime::from_date_and_time(2024, 2, 29, 12, 30, 10).unwrap())
}

fn local_seconds() -> u64 {
    let civil = jiff::civil::date(2024, 2, 29).at(12, 30, 10, 0);
    let stamp = jiff::tz::TimeZone::system().to_timestamp(civil).unwrap();
    stamp.as_second().try_into().unwrap()
}

fn stamped_zip(folder: &TempDir, header: u16, data: &[u8]) -> Option<u64> {
    let path = folder.path().join("stamped.zip");
    let mut zip = ZipWriter::new(File::create(&path).unwrap());
    let mut options = FullFileOptions::default();
    options.add_extra_field(header, data, true).unwrap();
    zip.start_file("notes.txt", options).unwrap();
    zip.finish().unwrap();
    let mut tree = ArchiveLibrary::default().open(&path).unwrap();
    tree.find("notes.txt").unwrap().modified_seconds
}

fn zip_file(folder: &TempDir) -> PathBuf {
    let path = folder.path().join("files.zip");
    let mut zip = ZipWriter::new(File::create(&path).unwrap());
    zip.start_file("notes.txt", options()).unwrap();
    zip.write_all(NOTES.as_bytes()).unwrap();
    zip.start_file("2024/trip/photo.jpg", options()).unwrap();
    zip.write_all(PHOTO.as_bytes()).unwrap();
    zip.start_file("../outside.txt", options()).unwrap();
    zip.write_all(b"bad").unwrap();
    zip.add_symlink("link", "/etc/passwd", options()).unwrap();
    zip.finish().unwrap();
    path
}

fn tar_bytes() -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());
    add_to_tar(&mut tar, "./notes.txt", NOTES);
    add_to_tar(&mut tar, "./2024/trip/photo.jpg", PHOTO);
    tar.into_inner().unwrap()
}

fn add_to_tar(tar: &mut tar::Builder<Vec<u8>>, name: &str, text: &str) {
    let mut header = tar::Header::new_gnu();
    header.set_size(text.len() as u64);
    header.set_mode(0o644);
    header.set_mtime(CHANGED);
    tar.append_data(&mut header, name, text.as_bytes()).unwrap();
}

fn written(folder: &TempDir, name: &str, bytes: &[u8]) -> PathBuf {
    let path = folder.path().join(name);
    fs::write(&path, bytes).unwrap();
    path
}

fn gzip() -> Vec<u8> {
    let mut out = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    out.write_all(&tar_bytes()).unwrap();
    out.finish().unwrap()
}

fn bzip() -> Vec<u8> {
    let mut out = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::fast());
    out.write_all(&tar_bytes()).unwrap();
    out.finish().unwrap()
}

fn xz() -> Vec<u8> {
    let options = lzma_rust2::XzOptions::with_preset(1);
    let mut out = lzma_rust2::XzWriter::new(Vec::new(), options).unwrap();
    out.write_all(&tar_bytes()).unwrap();
    out.finish().unwrap()
}

fn zstd() -> Vec<u8> {
    ruzstd::encoding::compress_to_vec(
        tar_bytes().as_slice(),
        ruzstd::encoding::CompressionLevel::Fastest,
    )
}

fn seven_zip(folder: &TempDir) -> PathBuf {
    let path = folder.path().join("files.7z");
    let mut writer = ArchiveWriter::create(&path).unwrap();
    writer
        .push_archive_entry(ArchiveEntry::new_file("notes.txt"), Some(NOTES.as_bytes()))
        .unwrap();
    writer
        .push_archive_entry(
            ArchiveEntry::new_file("2024/trip/photo.jpg"),
            Some(PHOTO.as_bytes()),
        )
        .unwrap();
    writer.finish().unwrap();
    path
}

fn names(path: &Path, folder: &str) -> Vec<String> {
    let mut entries = ArchiveLibrary::default()
        .open(path)
        .unwrap()
        .list(folder)
        .unwrap();
    entries.sort_by(|one, two| one.name.cmp(&two.name));
    entries.into_iter().map(|entry| entry.name).collect()
}

fn read(path: &Path, inner: &str, part: std::ops::Range<u64>) -> Result<String, ArchiveError> {
    let mut out = Vec::new();
    ArchiveLibrary::default()
        .open(path)?
        .copy(inner, part, &mut out)?;
    Ok(String::from_utf8(out).unwrap())
}

fn contents(path: &Path) -> (Vec<String>, Vec<String>, String, String) {
    (
        names(path, ""),
        names(path, "2024/trip"),
        read(path, "2024/trip/photo.jpg", 0..PHOTO.len() as u64).unwrap(),
        read(path, "notes.txt", 6..10).unwrap(),
    )
}

fn expected() -> (Vec<String>, Vec<String>, String, String) {
    (
        vec![String::from("2024"), String::from("notes.txt")],
        vec![String::from("photo.jpg")],
        PHOTO.to_string(),
        String::from("from"),
    )
}

#[test]
fn a_zip_file_opens_without_links_and_paths_that_lead_out() {
    let folder = TempDir::new().unwrap();
    assert_eq!(contents(&zip_file(&folder)), expected());
}

#[test]
fn a_tar_file_opens() {
    let folder = TempDir::new().unwrap();
    assert_eq!(
        contents(&written(&folder, "a.tar", &tar_bytes())),
        expected()
    );
}

#[test]
fn a_gzip_tar_file_opens() {
    let folder = TempDir::new().unwrap();
    assert_eq!(contents(&written(&folder, "a.tar.gz", &gzip())), expected());
}

#[test]
fn a_bzip_tar_file_opens() {
    let folder = TempDir::new().unwrap();
    assert_eq!(contents(&written(&folder, "a.tbz2", &bzip())), expected());
}

#[test]
fn an_xz_tar_file_opens() {
    let folder = TempDir::new().unwrap();
    assert_eq!(contents(&written(&folder, "a.tar.xz", &xz())), expected());
}

#[test]
fn a_zstd_tar_file_opens() {
    let folder = TempDir::new().unwrap();
    assert_eq!(
        contents(&written(&folder, "a.tar.zst", &zstd())),
        expected()
    );
}

#[test]
fn a_seven_zip_file_opens() {
    let folder = TempDir::new().unwrap();
    assert_eq!(contents(&seven_zip(&folder)), expected());
}

#[test]
fn an_entry_has_its_size_and_date() {
    let folder = TempDir::new().unwrap();
    let mut tree = ArchiveLibrary::default().open(&zip_file(&folder)).unwrap();
    let expected = TreeEntry {
        name: String::from("notes.txt"),
        folder: false,
        size_bytes: NOTES.len() as u64,
        modified_seconds: Some(local_seconds()),
    };
    assert_eq!(tree.find("notes.txt"), Ok(expected));
}

#[test]
fn a_tar_entry_has_its_date() {
    let folder = TempDir::new().unwrap();
    let path = written(&folder, "a.tar", &tar_bytes());
    let mut tree = ArchiveLibrary::default().open(&path).unwrap();
    assert_eq!(
        tree.find("notes.txt").unwrap().modified_seconds,
        Some(CHANGED)
    );
}

#[test]
fn a_file_inside_is_not_a_folder() {
    let folder = TempDir::new().unwrap();
    let mut tree = ArchiveLibrary::default().open(&zip_file(&folder)).unwrap();
    assert_eq!(tree.list("notes.txt"), Err(ArchiveError::NotAFolder));
}

#[test]
fn a_folder_inside_is_not_a_file() {
    let folder = TempDir::new().unwrap();
    assert_eq!(
        read(&zip_file(&folder), "2024", 0..1),
        Err(ArchiveError::NotAFile)
    );
}

#[test]
fn a_missing_item_is_not_found() {
    let folder = TempDir::new().unwrap();
    assert_eq!(
        read(&zip_file(&folder), "gone.txt", 0..1),
        Err(ArchiveError::NotFound)
    );
}

#[test]
fn a_file_that_is_shorter_than_asked_is_an_error() {
    let folder = TempDir::new().unwrap();
    assert!(read(&zip_file(&folder), "notes.txt", 0..1_000).is_err());
}

#[test]
fn a_damaged_file_is_an_error() {
    let folder = TempDir::new().unwrap();
    let path = written(&folder, "broken.zip", b"this is not a zip file");
    assert!(matches!(
        ArchiveLibrary::default().open(&path).err(),
        Some(ArchiveError::Unreadable(_))
    ));
}

#[test]
fn a_changed_file_is_read_again() {
    let folder = TempDir::new().unwrap();
    let library = ArchiveLibrary::default();
    let path = written(&folder, "a.tar", &tar_bytes());
    library.open(&path).unwrap();
    let mut tar = tar::Builder::new(Vec::new());
    add_to_tar(&mut tar, "new.txt", &"n".repeat(20_000));
    fs::write(&path, tar.into_inner().unwrap()).unwrap();
    let entries = library.open(&path).unwrap().list("").unwrap();
    assert_eq!(entries[0].name, "new.txt");
}

#[test]
fn only_known_endings_open() {
    let names = [
        "a.ZIP", "a.tar.gz", "a.tgz", "a.7z", "a.gz", "a.rar", "zip", "a.txt",
    ];
    assert_eq!(
        names.map(ArchiveLibrary::opens),
        [true, true, true, true, false, false, false, false]
    );
}

#[test]
fn a_unix_time_in_a_zip_file_wins() {
    let folder = TempDir::new().unwrap();
    let mut data = vec![1];
    data.extend(1_700_000_000_u32.to_le_bytes());
    assert_eq!(stamped_zip(&folder, 0x5455, &data), Some(1_700_000_000));
}

#[test]
fn a_windows_time_in_a_zip_file_wins() {
    let folder = TempDir::new().unwrap();
    let ticks = (1_700_000_000_u64 + 11_644_473_600) * 10_000_000;
    let mut data = vec![0, 0, 0, 0, 1, 0, 24, 0];
    data.extend([ticks, ticks, ticks].map(u64::to_le_bytes).concat());
    assert_eq!(stamped_zip(&folder, 0x000a, &data), Some(1_700_000_000));
}
