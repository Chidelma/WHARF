use std::fs::{self, File};
use std::io;
use std::path::PathBuf;

use flate2::read::GzDecoder;
use sluice_archives::{ArchiveError, LocalTime, ReadTree};
use sluice_disks::DiskOpener;
use tempfile::TempDir;

const NOTES: &str = "hello from inside";
const PHOTO: &str = "photo bytes";
const CHANGED: u64 = 1_709_227_810;
const LINES_BYTES: u64 = 99_000;

struct TestDisk {
    folder: TempDir,
    path: PathBuf,
}

impl TestDisk {
    fn new(name: &str) -> Self {
        let disk = Self::empty(name);
        let mut packed = Self::packed(&format!("{name}.gz"));
        io::copy(&mut packed, &mut File::create(&disk.path).unwrap()).unwrap();
        disk
    }

    fn bundle(name: &str) -> Self {
        let disk = Self::empty(name);
        let packed = Self::packed(&format!("{name}.tar.gz"));
        tar::Archive::new(packed)
            .unpack(disk.folder.path())
            .unwrap();
        disk
    }

    fn with_bytes(name: &str, bytes: &[u8]) -> Self {
        let disk = Self::empty(name);
        fs::write(&disk.path, bytes).unwrap();
        disk
    }

    fn empty(name: &str) -> Self {
        let folder = TempDir::new().unwrap();
        let path = folder.path().join(name);
        Self { folder, path }
    }

    fn packed(name: &str) -> GzDecoder<File> {
        let images = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/images");
        GzDecoder::new(File::open(images.join(name)).unwrap())
    }

    fn tree(&self) -> Box<dyn ReadTree> {
        DiskOpener::open(&self.path).unwrap()
    }

    fn error(&self) -> ArchiveError {
        DiskOpener::open(&self.path).err().unwrap()
    }

    fn message(&self) -> String {
        self.error().to_string()
    }
}

struct Checked;

impl Checked {
    fn volume(tree: &mut dyn ReadTree, start: &str) {
        Self::names(tree, start);
        Self::dates(tree, start);
        Self::contents(tree, start);
        Self::errors(tree, start);
    }

    fn names(tree: &mut dyn ReadTree, start: &str) {
        let top = names_in(tree, start);
        let wanted = ["2024", "empty.txt", "lines.txt", "notes.txt"];
        assert_eq!(top, wanted.map(String::from));
        assert_eq!(names_in(tree, &format!("{start}2024/trip")), ["photo.jpg"]);
    }

    fn dates(tree: &mut dyn ReadTree, start: &str) {
        let notes = tree.find(&format!("{start}notes.txt")).unwrap();
        assert_eq!(notes.name, "notes.txt");
        let minute = notes.modified_seconds.map(Self::minute).unwrap();
        assert!([CHANGED / 60, Self::clock_time()].contains(&minute));
        assert_eq!(notes.size_bytes, NOTES.len() as u64);
        assert!(!notes.folder);
        assert!(tree.find(&format!("{start}2024")).unwrap().folder);
    }

    fn clock_time() -> u64 {
        Self::minute(LocalTime::seconds((2024, 2, 29), (12, 30, 10)).unwrap())
    }

    fn minute(seconds: u64) -> u64 {
        seconds / 60
    }

    fn contents(tree: &mut dyn ReadTree, start: &str) {
        let photo = format!("{start}2024/trip/photo.jpg");
        assert_eq!(text(tree, &photo, 0..PHOTO.len() as u64), PHOTO);
        assert_eq!(text(tree, &format!("{start}notes.txt"), 6..10), "from");
        let lines = format!("{start}lines.txt");
        assert_eq!(text(tree, &lines, 88_000..88_010), "line 08000");
        assert_eq!(text(tree, &lines, 0..LINES_BYTES).lines().count(), 9_000);
        assert_eq!(text(tree, &format!("{start}empty.txt"), 0..0), "");
    }

    fn errors(tree: &mut dyn ReadTree, start: &str) {
        let missing = format!("{start}missing.txt");
        assert_eq!(tree.find(&missing), Err(ArchiveError::NotFound));
        assert_eq!(
            tree.list(&format!("{start}notes.txt")),
            Err(ArchiveError::NotAFolder)
        );
        assert_eq!(
            tree.copy(&missing, 0..1, &mut Vec::new()),
            Err(ArchiveError::NotFound)
        );
    }
}

fn names_in(tree: &mut dyn ReadTree, folder: &str) -> Vec<String> {
    let mut names: Vec<String> = tree
        .list(folder.trim_end_matches('/'))
        .unwrap()
        .into_iter()
        .map(|entry| entry.name)
        .filter(|name| name != "lost+found")
        .collect();
    names.sort();
    names
}

fn text(tree: &mut dyn ReadTree, path: &str, part: std::ops::Range<u64>) -> String {
    let mut bytes = Vec::new();
    tree.copy(path, part, &mut bytes).unwrap();
    String::from_utf8(bytes).unwrap()
}

fn one_volume(name: &str) {
    Checked::volume(TestDisk::new(name).tree().as_mut(), "");
}

fn two_volumes(name: &str) {
    let mut tree = TestDisk::new(name).tree();
    assert_eq!(names_in(tree.as_mut(), ""), ["PHOTOS", "photos"]);
    Checked::volume(tree.as_mut(), "photos/");
    Checked::volume(tree.as_mut(), "PHOTOS/");
}

#[test]
fn opens_a_zlib_dmg() {
    one_volume("hfs.dmg");
}

#[test]
fn opens_a_bzip2_dmg() {
    one_volume("hfs-bzip.dmg");
}

#[test]
fn opens_an_xz_dmg() {
    one_volume("hfs-xz.dmg");
}

#[test]
fn opens_a_dmg_with_an_old_apple_partition_table() {
    one_volume("hfs-apm.dmg");
}

#[test]
fn opens_an_lzfse_dmg_with_apfs() {
    one_volume("apfs.dmg");
}

#[test]
fn opens_a_plain_dmg_with_exfat() {
    one_volume("exfat.dmg");
}

#[test]
fn opens_a_sparse_image() {
    one_volume("hfs.sparseimage");
}

#[test]
fn opens_a_sparse_bundle() {
    Checked::volume(TestDisk::bundle("hfs.sparsebundle").tree().as_mut(), "");
}

#[test]
fn opens_a_fat_disk() {
    one_volume("fat.img");
}

#[test]
fn opens_an_ext4_disk() {
    one_volume("ext4.img");
}

#[test]
fn opens_an_ntfs_disk() {
    one_volume("ntfs.img");
}

#[test]
fn opens_an_iso_disc_with_its_long_names() {
    one_volume("joliet.iso");
}

#[test]
fn opens_a_udf_disc() {
    one_volume("udf.iso");
}

#[test]
fn shows_each_volume_of_a_plain_disk() {
    two_volumes("two.img");
}

#[test]
fn opens_a_qcow2_disk() {
    two_volumes("two.qcow2");
}

#[test]
fn opens_a_packed_qcow2_disk() {
    two_volumes("two-packed.qcow2");
}

#[test]
fn opens_a_zstd_qcow2_disk() {
    two_volumes("two-zstd.qcow2");
}

#[test]
fn opens_a_vmdk_disk() {
    two_volumes("two.vmdk");
}

#[test]
fn opens_a_packed_vmdk_disk() {
    two_volumes("two-stream.vmdk");
}

#[test]
fn opens_a_growing_vhd_disk() {
    two_volumes("two.vhd");
}

#[test]
fn opens_a_fixed_vhd_disk() {
    two_volumes("two-fixed.vhd");
}

#[test]
fn opens_a_vhdx_disk() {
    two_volumes("two.vhdx");
}

#[test]
fn opens_a_vdi_disk() {
    two_volumes("two.vdi");
}

#[test]
fn finds_the_top_and_the_volumes() {
    let mut tree = TestDisk::new("two.img").tree();
    assert!(tree.find("").unwrap().folder);
    assert_eq!(tree.find("photos").unwrap().name, "photos");
    assert_eq!(tree.find("other"), Err(ArchiveError::NotFound));
}

#[test]
fn says_when_a_dmg_is_locked() {
    let disk = TestDisk::with_bytes("locked.dmg", &[b"encrcdsa".as_slice(), &[0; 2048]].concat());
    assert_eq!(disk.error(), ArchiveError::Locked);
}

#[test]
fn says_when_a_sparse_bundle_is_locked() {
    let disk = TestDisk::bundle("hfs.sparsebundle");
    fs::write(disk.path.join("token"), b"key").unwrap();
    assert_eq!(disk.error(), ArchiveError::Locked);
}

#[test]
fn says_when_a_windows_volume_is_locked() {
    let bytes = [b"\xEB\x58\x90-FVE-FS-".as_slice(), &[0; 2048]].concat();
    let mut tree = TestDisk::with_bytes("locked.img", &bytes).tree();
    assert_eq!(tree.list(""), Err(ArchiveError::Locked));
    assert_eq!(tree.find("notes.txt"), Err(ArchiveError::Locked));
    assert_eq!(
        tree.copy("notes.txt", 0..1, &mut Vec::new()),
        Err(ArchiveError::Locked)
    );
}

#[test]
fn says_when_a_disk_needs_another_file() {
    assert!(
        TestDisk::new("child.qcow2")
            .message()
            .contains("another disk file")
    );
    let disk = TestDisk::new("two.vmdk");
    let mut bytes = fs::read(&disk.path).unwrap();
    let mark = b"parentCID=ffffffff";
    let start = bytes.windows(mark.len()).position(|part| part == mark);
    bytes[start.unwrap() + mark.len() - 1] = b'0';
    fs::write(&disk.path, bytes).unwrap();
    assert!(disk.message().contains("another disk file"));
}

#[test]
fn says_when_a_disk_is_stored_in_several_files() {
    let disk = TestDisk::with_bytes("split.vmdk", b"# Disk DescriptorFile\nversion=1\n");
    assert!(disk.message().contains("several files"));
}

#[test]
fn says_when_a_vhdx_disk_was_not_closed() {
    let disk = TestDisk::new("two.vhdx");
    let mut bytes = fs::read(&disk.path).unwrap();
    bytes[64 * 1024 + 48] = 1;
    bytes[128 * 1024 + 48] = 1;
    fs::write(&disk.path, bytes).unwrap();
    assert!(disk.message().contains("not closed cleanly"));
}

#[test]
fn says_when_the_files_are_stored_in_an_unknown_way() {
    let empty = TestDisk::with_bytes("empty.img", b"");
    let zeros = TestDisk::with_bytes("zeros.iso", &[0; 100_000]);
    assert!(empty.message().contains("does not know"));
    assert!(zeros.message().contains("does not know"));
}

#[test]
fn refuses_a_damaged_block_table() {
    let mut bytes = vec![0; 4096];
    bytes[..4].copy_from_slice(b"sprs");
    let disk = TestDisk::with_bytes("damaged.sparseimage", &bytes);
    assert!(disk.message().contains("damaged"));
}

#[test]
fn opens_only_names_of_disk_images() {
    assert!(DiskOpener::opens("System.DMG"));
    assert!(DiskOpener::opens("Backup.sparsebundle"));
    assert!(!DiskOpener::opens("notes.txt"));
}
