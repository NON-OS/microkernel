// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! What a plugged-in drive holds, looked at before anything is read from
//! it or written to it: each image the Linux tools made names its format
//! and the label its tool wrote, a partitioned drive its first volume, and
//! a drive holding none of them says so, as one whose volume is damaged
//! says that.

#[path = "common/sparse.rs"]
mod sparse;

use nonos_foreign_fs::look::{look, Format, Look, Volume};
use nonos_foreign_fs::{FsError, Sectors, SECTOR};
use sparse::Image;

fn volume(name: &str) -> Volume {
    match look(&mut Image::load(name)) {
        Look::Volume(v) => v,
        other => panic!("{name}: {other:?}"),
    }
}

#[test]
fn each_format_is_named_with_the_label_its_tool_wrote() {
    for (name, format, label) in [
        ("fat12", Format::Fat12, "NONOS12"),
        ("fat16", Format::Fat16, "NONOS16"),
        ("fat32", Format::Fat32, "NONOS32"),
        ("exfat", Format::ExFat, "NONOSX"),
        ("ext4_1k", Format::Ext4, "NONOSE4"),
        ("ext4_4k", Format::Ext4, "NONOSE4"),
        ("ntfs", Format::Ntfs, "NONOSNT"),
    ] {
        let count = Image::load(name).count();
        let v = volume(name);
        assert_eq!(v.format, format, "{name}");
        assert_eq!(v.label.as_deref(), Some(label), "{name}");
        assert_eq!((v.first, v.sectors), (0, count), "{name}: a drive with no table is one volume");
    }
}

#[test]
fn only_ntfs_is_left_unwritten() {
    for f in [Format::Fat12, Format::Fat16, Format::Fat32, Format::ExFat, Format::Ext4] {
        assert!(f.writes(), "{f:?}");
    }
    assert!(!Format::Ntfs.writes());
    let names: Vec<_> = [Format::Fat32, Format::ExFat, Format::Ext4, Format::Ntfs]
        .iter()
        .map(|f| f.name())
        .collect();
    assert_eq!(names, ["FAT32", "exFAT", "ext4", "NTFS"]);
}

#[test]
fn a_partitioned_drive_shows_its_first_volume_and_a_label_of_no_name_is_none() {
    let v = volume("mbr_fat32");
    assert_eq!((v.format, v.first), (Format::Fat32, 2048));
    // mkfs.vfat given no -n writes "NO NAME", which is no name.
    assert_eq!(v.label, None);
    let v = volume("gpt_fat16_fat12");
    assert_eq!((v.format, v.first, v.sectors), (Format::Fat16, 2048, 40960));
}

#[test]
fn a_drive_holding_none_of_them_is_unknown() {
    let mut blank = Image { bytes: vec![0u8; 4096 * SECTOR], reads: 0 };
    assert_eq!(look(&mut blank), Look::Unknown);
    let mut noise = Image { bytes: vec![0u8; 4096 * SECTOR], reads: 0 };
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    for b in noise.bytes.iter_mut() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *b = x as u8;
    }
    assert_eq!(look(&mut noise), Look::Unknown);
}

#[test]
fn a_matched_volume_that_does_not_add_up_is_unreadable_not_unknown() {
    let mut img = Image::load("fat32");
    // Zero FATs: the boot sector still reads as FAT, but cannot be one.
    img.bytes[16] = 0;
    match look(&mut img) {
        Look::Unreadable(FsError::Corrupt(_)) => {}
        other => panic!("{other:?}"),
    }
}

#[test]
fn looking_writes_nothing() {
    for name in ["fat12", "fat32", "exfat", "ext4_4k", "ntfs", "mbr_fat32"] {
        let mut img = Image::load(name);
        let before = img.bytes.clone();
        let _ = look(&mut img);
        assert!(img.bytes == before, "{name}");
    }
}

#[test]
fn a_label_of_spaces_padding_or_control_bytes_reads_as_written_or_none() {
    let mut img = Image::load("fat16");
    img.bytes[43..54].copy_from_slice(b"  Holiday  ");
    assert_eq!(volume_of(&mut img).label.as_deref(), Some("Holiday"));
    img.bytes[43..54].copy_from_slice(b"           ");
    assert_eq!(volume_of(&mut img).label, None);
    img.bytes[43..54].copy_from_slice(b"BAD\x07NAME   ");
    assert_eq!(volume_of(&mut img).label, None);
    img.bytes[43..54].copy_from_slice(b"CAF\xC9       ");
    assert_eq!(volume_of(&mut img).label, None, "a byte of an unknown code page is no name");
    // Without the extended boot signature the field is not there.
    img.bytes[43..54].copy_from_slice(b"HOLIDAY    ");
    img.bytes[38] = 0;
    assert_eq!(volume_of(&mut img).label, None);
}

fn volume_of(img: &mut Image) -> Volume {
    match look(img) {
        Look::Volume(v) => v,
        other => panic!("{other:?}"),
    }
}
