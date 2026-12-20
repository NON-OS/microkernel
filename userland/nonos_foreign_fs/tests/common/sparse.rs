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

//! A test image rebuilt from the non-zero sectors testimages/sparse.py kept,
//! served as a sector source that counts its reads and can be damaged.

use nonos_foreign_fs::{FsError, Sectors, SectorsMut, SECTOR};

/// The top bit of a sector number: the sector is one byte repeated.
const FILL: u64 = 1 << 63;

pub struct Image {
    pub bytes: Vec<u8>,
    pub reads: u64,
}

impl Image {
    pub fn load(name: &str) -> Image {
        let path = format!("{}/testimages/{name}.sparse", env!("CARGO_MANIFEST_DIR"));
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
        Image { bytes, reads: 0 }
    }
}

impl Sectors for Image {
    fn read(&mut self, lba: u64, out: &mut [u8]) -> Result<(), FsError> {
        let at = lba as usize * SECTOR;
        let src = self.bytes.get(at..at + out.len()).ok_or(FsError::Device)?;
        out.copy_from_slice(src);
        self.reads += 1;
        Ok(())
    }

    fn count(&self) -> u64 {
        (self.bytes.len() / SECTOR) as u64
    }
}

/// Writes land in the bytes at once: the image models no cache, so a flush
/// has nothing to do.
impl SectorsMut for Image {
    fn write(&mut self, lba: u64, data: &[u8]) -> Result<(), FsError> {
        let at = lba as usize * SECTOR;
        let dst = self.bytes.get_mut(at..at + data.len()).ok_or(FsError::Device)?;
        dst.copy_from_slice(data);
        Ok(())
    }

    fn flush(&mut self) -> Result<(), FsError> {
        Ok(())
    }
}
