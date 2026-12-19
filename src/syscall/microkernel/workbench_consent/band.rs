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
//! `MkConsentBand`: the consent band, for the process holding the screen
//! once a GPU driver has taken the scanout (security/workbench/ask/
//! driver_band.rs). Any other caller is refused, so no other process learns
//! a code. Cap-gated on `Mmio` at the contract layer, as `MkBootFramebuffer`.
//!
//! The caller names the size of the screen it shows; the band is written
//! as B,G,R,X words, a row the width of the screen, for its bottom rows.
//! The answer is 0 when nothing changed, `1 << 32 | top` when the band was
//! written for rows `top` down, and `2 << 32 | top` when those rows are to
//! show the picture of the caller again.

use crate::hardware::broker;
use crate::process::current_pid;
use crate::security::workbench::ask::{hand, Band};
use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOMEM, ERRNO_PERM};
use crate::usercopy::{copy_to_user, validate_user_write};

/// The widest or tallest screen the band is drawn for.
const SIDE_MAX: u64 = 8192;
/// Hand the band even when unchanged: a frame may have covered its rows.
const AGAIN: u64 = 1;

pub fn sys_consent_band(width: u64, height: u64, flags: u64, out: u64, out_len: u64) -> i64 {
    let Some(pid) = current_pid() else {
        return ERRNO_PERM;
    };
    if !broker::holds_scanout(broker::holder_of(pid)) {
        return ERRNO_PERM;
    }
    let sides = 1..=SIDE_MAX;
    if !sides.contains(&width) || !sides.contains(&height) || flags & !AGAIN != 0 {
        return ERRNO_INVAL;
    }
    let (w, h) = (width as u32, height as u32);
    let (_, rows) = crate::security::workbench::band_of(w, h);
    let need = u64::from(rows) * width * 4;
    if out_len < need {
        return ERRNO_INVAL;
    }
    let Ok(len) = usize::try_from(need) else { return ERRNO_INVAL };
    if out == 0 || validate_user_write(out, len).is_err() {
        return ERRNO_FAULT;
    }
    match hand(w, h, flags & AGAIN != 0) {
        None => ERRNO_NOMEM,
        Some(Band::Unchanged) => 0,
        Some(Band::Clear { top }) => (2 << 32) | i64::from(top),
        Some(Band::Show { top, px }) => {
            // SAFETY: px is a live Vec of u32, which has no padding, so its
            // len * 4 bytes from its start are initialised and readable as u8.
            let bytes =
                unsafe { core::slice::from_raw_parts(px.as_ptr().cast::<u8>(), px.len() * 4) };
            if copy_to_user(out, bytes).is_err() {
                return ERRNO_FAULT;
            }
            (1 << 32) | i64::from(top)
        }
    }
}
