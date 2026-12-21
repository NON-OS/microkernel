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

//! The NTFS image changed where a reader could be misled: a record torn in
//! its write, a stream marked compressed or encrypted, a boot sector that
//! puts the MFT off the volume. Each is refused by name.

#[path = "common/sparse.rs"]
mod sparse;

use nonos_foreign_fs::ntfs::Ntfs;
use nonos_foreign_fs::FsError;
use sparse::Image;

/// The MFT record of the file `name` (1 KiB records), found by its name;
/// the record of a directory whose index lists the name is passed over.
fn record_of(img: &Image, name: &str) -> usize {
    let utf16: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut at = 0;
    while let Some(i) = img.bytes[at..].windows(utf16.len()).position(|w| w == utf16) {
        let rec = (at + i) / 1024 * 1024;
        if &img.bytes[rec..rec + 4] == b"FILE" && u16_at(&img.bytes, rec + 22) & 2 == 0 {
            return rec;
        }
        at += i + 1;
    }
    panic!("no record for {name}");
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

#[test]
fn many_needs_index_records_beside_its_root() {
    let img = Image::load("ntfs");
    let name: Vec<u8> = "file17.txt".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let indx = img
        .bytes
        .chunks(4096)
        .any(|b| &b[..4] == b"INDX" && b.windows(name.len()).any(|w| w == name));
    assert!(indx, "the index of many/ lies in its root alone");
}

#[test]
fn a_record_torn_in_its_write_is_refused() {
    let mut img = Image::load("ntfs");
    let rec = record_of(&img, "frag.bin");
    img.bytes[rec + 1022] ^= 0xFF;
    let mut v = Ntfs::mount(img).expect("mount");
    assert_eq!(v.read("/frag.bin", 0, &mut [0u8; 8]), Err(FsError::Corrupt("torn record")));
    assert!(v.stat("/gap_b.bin").is_ok(), "one torn record leaves the others");
}

#[test]
fn a_compressed_or_encrypted_stream_is_refused() {
    for (flag, what) in [(0x0001u16, "a compressed NTFS file"), (0x4000, "an encrypted NTFS file")]
    {
        let mut img = Image::load("ntfs");
        let rec = record_of(&img, "Dir/Sub/deep.bin".rsplit('/').next().unwrap());
        let mut at = rec + u16_at(&img.bytes, rec + 20) as usize;
        while u16_at(&img.bytes, at) != 0x80 {
            let len = u16_at(&img.bytes, at + 4) as usize;
            assert!(len >= 24 && at + len < rec + 1024, "no data attribute");
            at += len;
        }
        let flags = u16_at(&img.bytes, at + 12) | flag;
        img.bytes[at + 12..at + 14].copy_from_slice(&flags.to_le_bytes());
        let r = Ntfs::mount(img).expect("mount").read("/Dir/Sub/deep.bin", 0, &mut [0u8; 8]);
        assert_eq!(r, Err(FsError::Refused(what)));
    }
}

#[test]
fn a_boot_sector_that_puts_the_mft_off_the_volume_is_refused() {
    let mut img = Image::load("ntfs");
    img.bytes[40..48].copy_from_slice(&16u64.to_le_bytes());
    assert_eq!(Ntfs::mount(img).err(), Some(FsError::Corrupt("MFT outside the volume")));
}
