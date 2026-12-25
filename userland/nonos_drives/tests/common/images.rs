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

//! The test images of nonos_foreign_fs (its testimages/README.md says what
//! each holds), rebuilt from the non-zero sectors kept.

const FILL: u64 = 1 << 63;
const SECTOR: usize = 512;

pub fn image(name: &str) -> Vec<u8> {
    let path =
        format!("{}/../nonos_foreign_fs/testimages/{name}.sparse", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert_eq!(&raw[..8], b"NSPARSE1", "{path}: not a sparse image");
    let sectors = u64::from_le_bytes(raw[8..16].try_into().unwrap()) as usize;
    let mut bytes = vec![0u8; sectors * SECTOR];
    let mut at = 16;
    while at < raw.len() {
        let tag = u64::from_le_bytes(raw[at..at + 8].try_into().unwrap());
        let lba = (tag & !FILL) as usize;
        let sector = &mut bytes[lba * SECTOR..(lba + 1) * SECTOR];
        if tag & FILL != 0 {
            sector.fill(raw[at + 8]);
            at += 9;
        } else {
            sector.copy_from_slice(&raw[at + 8..at + 8 + SECTOR]);
            at += 8 + SECTOR;
        }
    }
    bytes
}
