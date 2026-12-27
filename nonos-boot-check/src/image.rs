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

//! A `kernel.bin` cut as the loader cuts it: the 64-byte footer at its end
//! names the kernel bytes, which are measured, and the trailer, which is
//! checked. A footer that does not hold together gives nothing.

pub const FOOTER: usize = 64;
const MAGIC: &[u8; 8] = b"NONOSIMG";
const HAS_PROOF: u16 = 1;

/// The measured kernel bytes and the trailer, out of a whole `kernel.bin`.
pub struct Cut<'a> {
    pub kernel: &'a [u8],
    pub trailer: &'a [u8],
}

fn u32_at(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as usize
}

fn region(data: &[u8], offset: usize, size: usize, end: usize) -> Option<&[u8]> {
    let stop = offset.checked_add(size)?;
    (stop <= end).then(|| &data[offset..stop])
}

pub fn cut(data: &[u8]) -> Option<Cut<'_>> {
    let start = data.len().checked_sub(FOOTER)?;
    let f = &data[start..];
    let version = u16::from_le_bytes([f[8], f[9]]);
    let flags = u16::from_le_bytes([f[10], f[11]]);
    let total = u64::from_le_bytes(f[16..24].try_into().ok()?);
    if &f[..8] != MAGIC || version != 1 || total != data.len() as u64 || flags & HAS_PROOF == 0 {
        return None;
    }
    let kernel = region(data, u32_at(f, 24), u32_at(f, 28), start)?;
    let proof_size = u32_at(f, 44);
    if proof_size == 0 {
        return None;
    }
    let trailer = region(data, u32_at(f, 40), proof_size, start)?;
    Some(Cut { kernel, trailer })
}

/// The measurement a gate takes of a slot's image: the BLAKE3 of the kernel
/// bytes of a `kernel.bin` (the whole file when it has no footer), the PE
/// Authenticode digest of a loader. `None` for a loader that is not a PE.
pub fn measure(slot: crate::Slot, image: &[u8]) -> Option<[u8; 32]> {
    match slot {
        crate::Slot::Kernel => {
            let kernel = cut(image).map_or(image, |c| c.kernel);
            Some(*blake3::hash(kernel).as_bytes())
        }
        crate::Slot::Loader => nonos_boot_measure::authenticode::digest(image).ok(),
    }
}
