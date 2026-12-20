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

//! The test images make_*.sh wrote, each read once from its sparse file
//! (testimages/sparse.py) and kept for every later run.

use std::sync::OnceLock;

use nonos_foreign_fs::SECTOR;

/// The images make_*.sh wrote, in the order the first input byte picks.
pub const IMAGES: [&str; 9] = [
    "fat12",
    "fat16",
    "fat32",
    "exfat",
    "ext4_1k",
    "ext4_4k",
    "ntfs",
    "gpt_fat16_fat12",
    "mbr_fat32",
];

/// The top bit of a sector number in a sparse file: one byte repeated.
const FILL: u64 = 1 << 63;

fn load(name: &str) -> Vec<u8> {
    let path = format!("{}/../testimages/{name}.sparse", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let le = |at: usize| u64::from_le_bytes(raw[at..at + 8].try_into().unwrap_or([0; 8]));
    let mut bytes = vec![0u8; le(8) as usize * SECTOR];
    let mut at = 16;
    while at < raw.len() {
        let lba = (le(at) & !FILL) as usize;
        let sector = &mut bytes[lba * SECTOR..(lba + 1) * SECTOR];
        if le(at) & FILL != 0 {
            sector.fill(raw[at + 8]);
            at += 9;
        } else {
            sector.copy_from_slice(&raw[at + 8..at + 8 + SECTOR]);
            at += 8 + SECTOR;
        }
    }
    bytes
}

/// Image `i`, loaded on first use and kept for every later run.
pub fn image(i: usize) -> &'static [u8] {
    static ALL: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    &ALL.get_or_init(|| IMAGES.iter().map(|n| load(n)).collect())[i]
}
