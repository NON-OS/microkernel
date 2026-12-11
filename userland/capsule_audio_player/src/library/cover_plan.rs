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
//! The size a JPEG cover is decoded at, from its frame header alone. Pure,
//! and proven on the host (apps_proofs::library::cover_plan).
//!
//! The scale was picked for the target and then for the coefficient cap,
//! stopping at 1/8 whether or not the cap was met there, and the pixels were
//! allocated, infallibly, before the decoder applied the cap: a cover that
//! declared 65535 by 65535 asked for 256 MiB of a 128 MiB heap and ended
//! the player (NKA-2026-094). A plan now exists only when the coefficients
//! at its scale fit MAX_COEF and its pixels fit MAX_PIXELS.

/// The side a cover is decoded to at least: the largest the window draws.
pub const TARGET: u32 = 320;
/// Coefficient storage one JPEG decode may hold.
pub const MAX_COEF: usize = 8 * 1024 * 1024;
/// The most pixels a cover is decoded to: 16 MiB of ARGB.
pub const MAX_PIXELS: usize = 2048 * 2048;

/// A decode at 1/2^`shift`, giving `w` by `h` pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    pub shift: u32,
    pub w: usize,
    pub h: usize,
}

/// The plan for a `w` by `h` frame whose coefficients at 1/1, 1/2, 1/4 and
/// 1/8 take `coef`: the least scale-down that still covers the target, more
/// while the coefficients are over the cap; `None` when even 1/8 is over
/// either cap.
pub fn plan(w: u32, h: u32, coef: &[usize; 4]) -> Option<Plan> {
    let mut shift = 0u32;
    while shift < 3 && (w >> (shift + 1)) >= TARGET && (h >> (shift + 1)) >= TARGET {
        shift += 1;
    }
    while shift < 3 && coef[shift as usize] > MAX_COEF {
        shift += 1;
    }
    if coef[shift as usize] > MAX_COEF {
        return None;
    }
    let k = 8u64 >> shift;
    let pw = usize::try_from((u64::from(w) * k).div_ceil(8)).ok()?;
    let ph = usize::try_from((u64::from(h) * k).div_ceil(8)).ok()?;
    (pw.checked_mul(ph)? <= MAX_PIXELS).then_some(Plan { shift, w: pw, h: ph })
}
