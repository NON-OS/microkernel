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

//! Where the boot evidence lies behind the carried kernel
//! (carry_evidence), read before the MMU is on.

use crate::carry::{Carried, CarryError, HEADER_LEN};
use crate::carry_evidence::{self, Evidence};
use crate::fbcon::Console;

/// The evidence after the kernel, or none past the stage when nothing is
/// carried; `end` is `__image_end`, `top` the top of what iBoot loaded.
pub(super) fn find(carried: Carried, end: u64, top: u64) -> Result<Evidence, CarryError> {
    match carried {
        Carried::Image { at, len } => carry_evidence::find(at + len, top, two_words),
        Carried::Nothing => Ok(Evidence { end, ..Evidence::default() }),
    }
}

/// The 16 bytes at `at` as two words: the MMU is off, and Device memory
/// takes no unaligned access.
fn two_words(at: u64) -> [u8; HEADER_LEN as usize] {
    // SAFETY: `carry_evidence::find` passes only an eight-aligned address
    // whose 16 bytes lie below the top of what iBoot loaded.
    let w = |a: u64| unsafe { core::ptr::read_volatile(a as *const u64) }.to_le_bytes();
    let mut h = [0u8; HEADER_LEN as usize];
    h[..8].copy_from_slice(&w(at));
    h[8..].copy_from_slice(&w(at + 8));
    h
}

/// On the panel: the measurement of the stage (its first eight bytes) and
/// the evidence it hands over, so a kernel that cannot check the stage is
/// told apart from a stage that brought nothing to check.
pub(super) fn say(con: &mut Option<Console>, measured: Option<&[u8; 32]>, e: &Evidence) {
    let Some(c) = con else { return };
    match measured {
        Some(m) => {
            c.write(b"stage measurement ");
            c.hex(u64::from_be_bytes([m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7]]));
        }
        None => c.write(b"stage measurement: none"),
    }
    match (e.trailer, e.record) {
        (Some(t), Some(r)) => {
            c.write(b", trailer ");
            c.dec(t.1);
            c.write(b" B, boot-root record ");
            c.dec(r.1);
            c.write(b" B\n");
        }
        _ => c.write(b", no boot evidence carried\n"),
    }
}
