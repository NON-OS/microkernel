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

//! The kernel the stage carries: its signed image, as the UEFI loader reads
//! it from the ESP, appended to the raw stage. The raw file is the stage
//! padded out to `__image_end`, so the stage's `.bss` never lands on it,
//! then a header of `MAGIC` and the image's length (u64, little endian),
//! then the image. iBoot loads the whole file in one piece, so the image
//! lies in RAM right after the header, and below the top of what iBoot
//! placed for its payload.
//!
//! Nothing here trusts the image: it only finds it. `kernel_check` decides.

/// What starts the header, at the stage's end.
pub const MAGIC: [u8; 8] = *b"NONOSKRN";
/// The header's length: the magic and the image's length.
pub const HEADER_LEN: u64 = 16;
/// The largest image the stage takes: well past any kernel it will carry,
/// and small enough that a length read from a corrupted header cannot
/// reach past RAM unnoticed.
pub const MAX_IMAGE: u64 = 512 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carried {
    /// No header: a stage built without a kernel.
    Nothing,
    /// The image at `at`, `len` bytes long.
    Image { at: u64, len: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarryError {
    /// The header names an empty image, or one longer than `MAX_IMAGE`.
    BadLength,
    /// The image runs past the top of what iBoot placed.
    PastLoaded,
}

/// Read the header at `header_at`, from its first `HEADER_LEN` bytes,
/// and bound the image it names by `top`, the end of what iBoot loaded.
pub fn find(
    header_at: u64,
    header: &[u8; HEADER_LEN as usize],
    top: u64,
) -> Result<Carried, CarryError> {
    if header[..8] != MAGIC {
        return Ok(Carried::Nothing);
    }
    let mut len = [0u8; 8];
    len.copy_from_slice(&header[8..]);
    let len = u64::from_le_bytes(len);
    if len == 0 || len > MAX_IMAGE {
        return Err(CarryError::BadLength);
    }
    let at = header_at.checked_add(HEADER_LEN).ok_or(CarryError::PastLoaded)?;
    match at.checked_add(len) {
        Some(end) if end <= top => Ok(Carried::Image { at, len }),
        _ => Err(CarryError::PastLoaded),
    }
}
