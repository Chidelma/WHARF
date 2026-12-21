use std::path::Path;

use sluice_volumes::{LinuxMounts, MountEntry};

fn only(text: &str) -> MountEntry {
    let entries = LinuxMounts::parse(text);
    assert_eq!(entries.len(), 1);
    entries[0].clone()
}

#[test]
fn the_disks_of_the_server_are_left_out() {
    let text = "/dev/sda2 / ext4 rw 0 0\n/dev/sdb1 /media/sam/Photos exfat rw 0 0\nzpool/data /srv zfs rw 0 0";
    assert!(LinuxMounts::parse(text).is_empty());
}

#[test]
fn a_network_share_takes_its_folder_name() {
    assert_eq!(only("nas:/haven /mnt/haven nfs4 rw 0 0").name, "haven");
}

#[test]
fn a_samba_share_is_listed() {
    assert_eq!(
        only("//nas/share /mnt/share cifs rw 0 0").path,
        Path::new("/mnt/share")
    );
}

#[test]
fn spaces_in_folder_names_are_restored() {
    let entry = only("//nas/my /media/sam/My\\040Disk cifs rw 0 0");
    assert_eq!(entry.path, Path::new("/media/sam/My Disk"));
}

#[test]
fn system_mounts_are_left_out() {
    let text = "proc /proc proc rw 0 0\nsysfs /sys sysfs rw 0 0\ntmpfs /run tmpfs rw 0 0\noverlay / overlay rw 0 0";
    assert!(LinuxMounts::parse(text).is_empty());
}

#[test]
fn short_lines_are_left_out() {
    assert!(LinuxMounts::parse("broken line").is_empty());
}

#[test]
fn every_network_share_is_kept() {
    let text = "nas:/a /mnt/a nfs4 rw 0 0\n/dev/sda2 / ext4 rw 0 0\n//nas/b /mnt/b cifs rw 0 0";
    assert_eq!(LinuxMounts::parse(text).len(), 2);
}

#[test]
fn the_disks_of_the_computer_are_found_for_the_machine_sign_in() {
    let text = "/dev/sda2 / ext4 rw 0 0\n/dev/sdb1 /media/sam/Photos exfat rw 0 0\nnas:/haven /mnt/haven nfs4 rw 0 0";
    let entries = LinuxMounts::parse_machine(text);
    let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(names, ["Computer", "Photos"]);
    assert_eq!(entries[0].path, Path::new("/"));
}

#[test]
fn boot_and_system_folders_are_not_disks_of_the_computer() {
    let text = "/dev/sda1 /boot/efi vfat rw 0 0\n/dev/loop3 /snap/core/1 squashfs ro 0 0\n/dev/sda2 /var/lib/docker ext4 rw 0 0\nproc /proc proc rw 0 0";
    assert!(LinuxMounts::parse_machine(text).is_empty());
}
