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
//! The display queries, each answer returned by value.

use super::super::syscall::{call_raw, N_GFX_DISPLAY_DIMENSIONS};

fn ask(display: u32, mm: Option<&mut u32>, why: Option<&mut u32>) -> (i64, u32, u32) {
    let (mut w, mut h) = (0u32, 0u32);
    let mm = mm.map_or(0, |m| m as *mut u32 as u64);
    let why = why.map_or(0, |y| y as *mut u32 as u64);
    let args = [display as u64, &mut w as *mut u32 as u64, &mut h as *mut u32 as u64, mm, 0, 0];
    let args = if why == 0 { args } else { [args[0], args[1], args[2], 0, why, 0] };
    // SAFETY: every pointer is to a `u32` this call borrows mutably (two
    // locals, and the caller out values), and the kernel writes one `u32`
    // at each.
    let rc = unsafe { call_raw(N_GFX_DISPLAY_DIMENSIONS, args) };
    (rc, w, h)
}

/// The width and height of `display` in pixels.
pub fn display_size(display: u32) -> Result<(u32, u32), i64> {
    match ask(display, None, None) {
        (rc, _, _) if rc < 0 => Err(rc),
        (_, w, h) => Ok((w, h)),
    }
}

/// The physical size of the panel from its EDID: width in millimetres in the low
/// 16 bits, height in the high 16; 0 when the firmware gave none.
pub fn display_physical_mm(display: u32) -> Result<u32, i64> {
    let mut mm = 0u32;
    let (rc, _, _) = ask(display, Some(&mut mm), None);
    if rc < 0 {
        Err(rc)
    } else {
        Ok(mm)
    }
}

/// Why there is no boot framebuffer, as `nonos_display_refusal`: the call
/// result (-95 with a reason, 0 with a framebuffer) and the reason word.
pub fn display_refusal(display: u32) -> (i64, u32) {
    let mut why = 0u32;
    let (rc, _, _) = ask(display, None, Some(&mut why));
    (rc, why)
}
