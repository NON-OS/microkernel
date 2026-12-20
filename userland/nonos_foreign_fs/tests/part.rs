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

//! Partitioned drives made by sfdisk and sgdisk (testimages/make_part.sh):
//! the table read, each partition mounted through a window, its files read,
//! and a damaged GPT refused or read from its backup.

#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;

use nonos_foreign_fs::fat::{Fat, Width};
use nonos_foreign_fs::part::{partitions, Kind, Partition, Window};
use nonos_foreign_fs::FsError;
use sparse::Image;
use stream::stream;

/// The basic data GUID, as GPT stores it (mixed-endian).
const BASIC_DATA: [u8; 16] = [
    0xA2, 0xA0, 0xD0, 0xEB, 0xE5, 0xB9, 0x33, 0x44, 0x87, 0xC0, 0x68, 0xB6, 0xB7, 0x26, 0x99, 0xC7,
];

fn check_files(img: &mut Image, p: &Partition, width: Width) {
    let mut fat = Fat::mount(Window::new(img, p.first, p.sectors).expect("window")).expect("mount");
    assert_eq!(fat.width(), width, "{p:?}");
    let mut buf = vec![0u8; 40_000];
    let n = fat.read("/hello.txt", 0, &mut buf).expect("hello");
    assert_eq!(&buf[..n], b"hello from a FAT volume\n");
    let n = fat.read("/Dir/Sub/deep.bin", 0, &mut buf).expect("deep");
    assert_eq!(&buf[..n], &stream(1, 30_000)[..]);
}

#[test]
fn an_mbr_drive_gives_its_fat32_partition() {
    let mut img = Image::load("mbr_fat32");
    let parts = partitions(&mut img).expect("table");
    let want = Partition { index: 0, first: 2048, sectors: 80_000, kind: Kind::Mbr(0x0C) };
    assert_eq!(parts, vec![want]);
    check_files(&mut img, &parts[0], Width::Fat32);
}

#[test]
fn a_gpt_drive_gives_both_partitions_in_order() {
    let mut img = Image::load("gpt_fat16_fat12");
    let parts = partitions(&mut img).expect("table");
    let want = vec![
        Partition { index: 0, first: 2048, sectors: 40_960, kind: Kind::Gpt(BASIC_DATA) },
        Partition { index: 1, first: 43_008, sectors: 8_192, kind: Kind::Gpt(BASIC_DATA) },
    ];
    assert_eq!(parts, want);
    check_files(&mut img, &parts[0], Width::Fat16);
    check_files(&mut img, &parts[1], Width::Fat12);
}

#[test]
fn a_drive_formatted_whole_has_no_table() {
    for name in ["fat12", "fat16", "fat32"] {
        assert_eq!(partitions(&mut Image::load(name)), Ok(Vec::new()), "{name}");
    }
}

#[test]
fn a_broken_primary_gpt_header_gives_way_to_the_backup() {
    let mut img = Image::load("gpt_fat16_fat12");
    img.bytes[512 + 60] ^= 0xFF;
    assert_eq!(partitions(&mut img).map(|p| p.len()), Ok(2));
}

#[test]
fn a_gpt_with_both_headers_broken_is_refused() {
    let mut img = Image::load("gpt_fat16_fat12");
    let last = img.bytes.len() - 512;
    img.bytes[512 + 60] ^= 0xFF;
    img.bytes[last + 60] ^= 0xFF;
    assert_eq!(partitions(&mut img), Err(FsError::Corrupt("GPT header checksum")));
}

#[test]
fn a_changed_gpt_entry_fails_the_entries_checksum() {
    let mut img = Image::load("gpt_fat16_fat12");
    let mut both = img.bytes.clone();
    // The entry arrays: after the primary header, and before the backup one.
    img.bytes[1024 + 40] ^= 1;
    assert_eq!(partitions(&mut img).map(|p| p.len()), Ok(2), "the backup array still holds");
    let backup_array = both.len() - 512 - 128 * 128;
    both[1024 + 40] ^= 1;
    both[backup_array + 40] ^= 1;
    let mut img = Image { bytes: both, reads: 0 };
    assert_eq!(partitions(&mut img), Err(FsError::Corrupt("GPT entries checksum")));
}

#[test]
fn a_window_reads_nothing_past_its_partition() {
    let mut img = Image::load("mbr_fat32");
    let total = img.bytes.len() as u64 / 512;
    assert!(Window::new(&mut img, total - 10, 11).is_err());
    let mut w = Window::new(&mut img, 2048, 80_000).expect("window");
    use nonos_foreign_fs::Sectors;
    assert!(w.read(79_999, &mut [0u8; 512]).is_ok());
    assert!(w.read(79_999, &mut [0u8; 1024]).is_err());
}
