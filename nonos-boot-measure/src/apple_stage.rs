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

//! The measurement of the Apple first stage (nonos-apple-stage1), a loader
//! the kernel cannot hash by Authenticode: iBoot loads it as a raw image
//! inside a Mach-O, not a PE file. The stage relocates itself in place, so
//! its bytes change once it runs; the measurement reads every slot its
//! relocations write as zero, and so is the same over the file the build
//! enrols and over the stage that hands it over. SHA-256 under its own
//! domain, over the lengths and where the relocation table lies, then the
//! image with those slots zero.

use sha2::{Digest, Sha256};

const DOMAIN: &[u8] = b"NONOS 2026-12 apple stage1 image\0";
const RELA: usize = 24;
const R_AARCH64_RELATIVE: u64 = 1027;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageError {
    /// The relocation table does not lie inside the image in whole entries.
    Bounds,
    /// An entry is not R_AARCH64_RELATIVE, or names a slot that is not
    /// eight-aligned, not inside the image, or inside the table itself.
    Table,
}

/// `image`: the stage from its first byte to the end of its loaded data;
/// `rela`: where its .rela.dyn lies in it, start and end.
pub fn apple_stage1(image: &[u8], rela: (usize, usize)) -> Result<[u8; 32], StageError> {
    let (start, end) = rela;
    if start > end || end > image.len() || (end - start) % RELA != 0 {
        return Err(StageError::Bounds);
    }
    let table = &image[start..end];
    let word = |b: &[u8], at: usize| u64::from_le_bytes(b[at..at + 8].try_into().unwrap_or([0; 8]));
    let mut first = image.len();
    for e in table.chunks_exact(RELA) {
        let (at, info) = (word(e, 0) as usize, word(e, 8));
        let inside = at.checked_add(8).is_some_and(|x| x <= image.len());
        if info & 0xffff_ffff != R_AARCH64_RELATIVE
            || at % 8 != 0
            || !inside
            || (start..end).contains(&at)
        {
            return Err(StageError::Table);
        }
        first = first.min(at);
    }
    let slot = |at: usize| table.chunks_exact(RELA).any(|e| word(e, 0) as usize == at);
    let mut h = Sha256::new();
    h.update(DOMAIN);
    for v in [image.len(), start, end] {
        h.update((v as u64).to_le_bytes());
    }
    // Before the first slot the bytes go in whole; from it on, a word at a
    // time, a slot as zero.
    let first = first & !7;
    h.update(&image[..first]);
    for at in (first..image.len()).step_by(8) {
        let to = (at + 8).min(image.len());
        if slot(at) {
            h.update([0u8; 8]);
        } else {
            h.update(&image[at..to]);
        }
    }
    Ok(h.finalize().into())
}
