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

//! The exFAT image changed where a reader could be misled: the boot region,
//! one entry set, the valid length, the no-chain flag and the table. Each
//! change is refused, passed over, or read as the format says, and bytes
//! flipped at random never panic.

#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;

use nonos_foreign_fs::exfat::ExFat;
use nonos_foreign_fs::FsError;
use sparse::Image;
use stream::stream;

/// The byte offset of the File entry of `name`, found by its name entry.
fn file_entry(img: &Image, name: &str) -> usize {
    let utf16: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let at = img.bytes.windows(utf16.len()).position(|w| w == utf16).expect("name");
    let file = (at - 2) / 32 * 32 - 64;
    assert_eq!((img.bytes[file], img.bytes[file + 32]), (0x85, 0xC0), "{name}");
    file
}

/// Seal a changed set again, as the format sums it.
fn reseal(img: &mut Image, file: usize) {
    let len = 32 * (1 + img.bytes[file + 1] as usize);
    let sum = img.bytes[file..file + len].iter().enumerate().fold(0u16, |s, (i, &b)| match i {
        2 | 3 => s,
        _ => s.rotate_right(1).wrapping_add(b as u16),
    });
    img.bytes[file + 2..file + 4].copy_from_slice(&sum.to_le_bytes());
}

#[test]
fn a_changed_boot_sector_fails_its_checksum_but_a_flag_byte_does_not() {
    let mut img = Image::load("exfat");
    img.bytes[200] ^= 1;
    assert_eq!(ExFat::mount(img).err(), Some(FsError::Corrupt("exFAT boot checksum")));
    let mut img = Image::load("exfat");
    img.bytes[112] = 42;
    assert!(ExFat::mount(img).is_ok(), "PercentInUse is outside the sum");
}

#[test]
fn a_set_that_fails_its_checksum_is_passed_over_alone() {
    let mut img = Image::load("exfat");
    let file = file_entry(&img, "frag.bin");
    img.bytes[file + 32 + 24] ^= 1;
    let mut v = ExFat::mount(img).expect("mount");
    assert_eq!(v.stat("/frag.bin"), Err(FsError::NotFound));
    assert_eq!(v.stat("/gap_b.bin").map(|e| e.size), Ok(3_000));
}

#[test]
fn bytes_past_the_valid_length_read_as_zero() {
    let mut img = Image::load("exfat");
    let file = file_entry(&img, "frag.bin");
    img.bytes[file + 32 + 8..file + 32 + 16].copy_from_slice(&10_000u64.to_le_bytes());
    reseal(&mut img, file);
    let mut v = ExFat::mount(img).expect("mount");
    let mut got = vec![0xAAu8; 20_000];
    assert_eq!(v.read("/frag.bin", 0, &mut got), Ok(20_000));
    assert_eq!(&got[..10_000], &stream(4, 10_000)[..]);
    assert!(got[10_000..].iter().all(|&b| b == 0));
}

#[test]
fn a_run_with_no_chain_reads_without_the_table() {
    let clean = ExFat::mount(Image::load("exfat")).expect("mount");
    let g = clean.geometry();
    for (name, path, want) in [
        ("deep.bin", "/Dir/Sub/deep.bin", stream(1, 30_000)),
        ("frag.bin", "/frag.bin", stream(4, 20_000)),
    ] {
        let mut img = Image::load("exfat");
        let first =
            ExFat::mount(Image::load("exfat")).expect("mount").stat(path).expect("stat").first;
        let file = file_entry(&img, name);
        img.bytes[file + 33] |= 0x02;
        reseal(&mut img, file);
        let fat = (g.fat_offset + first as u64 * 4) as usize;
        img.bytes[fat..fat + 4].fill(0);
        let mut got = vec![0u8; want.len()];
        let read = ExFat::mount(img).expect("mount").read(path, 0, &mut got);
        match name {
            "deep.bin" => assert_eq!((read, &got[..]), (Ok(want.len()), &want[..]), "one run"),
            _ => {
                assert_ne!(&got[..], &want[..], "frag.bin is not one run, so the image holds a gap")
            }
        }
    }
}

#[test]
fn a_chain_that_loops_is_refused() {
    let mut v = ExFat::mount(Image::load("exfat")).expect("mount");
    let first = v.stat("/frag.bin").expect("stat").first;
    let at = (v.geometry().fat_offset + first as u64 * 4) as usize;
    let mut img = Image::load("exfat");
    img.bytes[at..at + 4].copy_from_slice(&first.to_le_bytes());
    let r = ExFat::mount(img).expect("mount").read("/frag.bin", 0, &mut [0u8; 64]);
    assert_eq!(r, Err(FsError::Corrupt("chain loops")));
}
