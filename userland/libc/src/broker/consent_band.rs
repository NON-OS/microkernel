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
//! The workbench consent strip, for the driver holding the screen once its
//! claim took the scanout of the boot framebuffer. The kernel paints the
//! strip; the driver lays the rows over its picture and shows them. Cap
//! requirement: `Mmio`; any process but the holder gets -EPERM.

use crate::syscall::{call_raw, N_MK_CONSENT_BAND};

/// Hand the band even when unchanged, after a frame that may cover it.
pub const CONSENT_BAND_AGAIN: u64 = 1;
/// 0 when nothing changed; else the top row in the low 32 bits and above
/// them 1 when the band was written for rows `top` down, 2 when those rows
/// are to show the picture again (`nonos_gfx_serve::band`); -EINVAL for a
/// screen side of 0 or over 8192, an unknown flag or an `out` shorter than
/// the band, -EFAULT for an `out` not writable, -ENOMEM.
#[no_mangle]
pub extern "C" fn mk_consent_band(
    width: u64,
    height: u64,
    flags: u64,
    out: *mut u8,
    out_len: u64,
) -> i64 {
    // SAFETY: the pointer is that of the caller, passed on as given; the
    // kernel checks it against the mappings of this process, so a wrong one
    // fails or reaches only this process.
    unsafe { call_raw(N_MK_CONSENT_BAND, [width, height, flags, out as u64, out_len, 0]) }
}
