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

//! Names on exFAT are compared in the upper case the up-case table of the
//! volume gives them. The table mkfs.exfat wrote is swapped here for a
//! small one that gives ü no upper case, so a lookup tells ü from Ü where
//! Unicode lower case would not; a table that fails its checksum leaves
//! lookups in lower case and refuses every write.

#[path = "common/sparse.rs"]
mod sparse;

use nonos_foreign_fs::exfat::ExFat;
use nonos_foreign_fs::FsError;
use sparse::Image;

const NAME: &str = "/Ünïcödé €.txt";

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// The byte offset of the up-case table entry in the root directory.
fn upcase_entry(img: &Image) -> usize {
    let b = &img.bytes;
    let sector = 1usize << b[108];
    let cluster = sector << b[109];
    let heap = u32_at(b, 88) as usize * sector;
    let root = heap + (u32_at(b, 96) as usize - 2) * cluster;
    (root..root + cluster).step_by(32).find(|&at| b[at] == 0x82).expect("an up-case entry")
}

/// Writes `units` as the table, with the length and checksum its entry
/// must carry; `sum_off` adds to the checksum to make it wrong.
fn swap_table(img: &mut Image, units: &[u16], sum_off: u32) {
    let at = upcase_entry(img);
    let b = &mut img.bytes;
    let sector = 1usize << b[108];
    let cluster = sector << b[109];
    let heap = u32_at(b, 88) as usize * sector;
    let table = heap + (u32_at(b, at + 20) as usize - 2) * cluster;
    let raw: Vec<u8> = units.iter().flat_map(|u| u.to_le_bytes()).collect();
    let sum = raw.iter().fold(0u32, |s, &x| s.rotate_right(1).wrapping_add(x as u32));
    b[table..table + raw.len()].copy_from_slice(&raw);
    b[at + 4..at + 8].copy_from_slice(&sum.wrapping_add(sum_off).to_le_bytes());
    b[at + 24..at + 32].copy_from_slice(&(raw.len() as u64).to_le_bytes());
}

/// a to z and Latin-1 à to þ in upper case, but for ü (and ÷, which has
/// none); every other unit is its own upper case.
fn without_u_umlaut() -> Vec<u16> {
    let mut t = vec![0xFFFF, 0x61];
    t.extend(0x41..=0x5A);
    t.extend([0xFFFF, 0xE0 - 0x7B]);
    t.extend((0xE0..=0xFE).map(|u| if u == 0xF7 || u == 0xFC { u } else { u - 0x20 }));
    t
}

#[test]
fn the_table_mkfs_wrote_folds_every_case() {
    let mut img = Image::load("exfat");
    let mut v = ExFat::mount(&mut img).expect("mount");
    for path in [NAME, "/ünïcödé €.txt", "/ÜNÏCÖDÉ €.TXT", "/HELLO.TXT"] {
        assert!(v.stat(path).is_ok(), "{path}");
    }
}

#[test]
fn a_lookup_follows_the_table_of_the_volume() {
    let mut img = Image::load("exfat");
    swap_table(&mut img, &without_u_umlaut(), 0);
    let mut v = ExFat::mount(&mut img).expect("mount");
    assert_eq!(v.stat("/ünïcödé €.txt").map(|e| e.name), Err(FsError::NotFound));
    assert!(v.stat("/ÜNÏCÖDÉ €.TXT").is_ok());
    assert!(v.stat("/HELLO.TXT").is_ok());
    v.write_file("/über.txt", b"u").expect("write");
    assert!(v.stat("/über.txt").is_ok());
    assert_eq!(v.stat("/Über.txt").map(|e| e.name), Err(FsError::NotFound));
}

#[test]
fn a_table_that_fails_its_checksum_reads_in_lower_case_and_writes_nothing() {
    let mut img = Image::load("exfat");
    swap_table(&mut img, &without_u_umlaut(), 1);
    let mut v = ExFat::mount(&mut img).expect("mount");
    assert!(v.stat("/ünïcödé €.txt").is_ok(), "lower case stands in");
    let refused = Err(FsError::Corrupt("up-case table checksum"));
    assert_eq!(v.write_file("/new.txt", b"x"), refused);
    assert_eq!(v.mkdir("/New"), refused);
}
