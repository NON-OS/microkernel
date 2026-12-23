// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Which display scans out the framebuffer: the one whose memory BAR it lies in.
//! The size of a BAR is not asked, since that takes a write to a register the
//! display is running from. A BAR is aligned to its size, so its address bounds
//! it, and the nearest BAR at or below an address is the only one that can
//! hold it. Pure over the reads of configuration space.

use super::endpoints::{endpoints, CLASS_DISPLAY, COMMAND};

const MEMORY: u32 = 1 << 1;
const FIRST_BAR: u32 = 0x10;
const BARS: u32 = 6;

/// The display at whose BAR the bytes from `fb.0`, `fb.1` of them, lie. `None`
/// when no BAR of a display holds them, as with memory the firmware lent it.
pub fn scanout_owner(read: &mut impl FnMut(u32) -> u32, fb: (u64, u64)) -> Option<u32> {
    let end = fb.0.checked_add(fb.1)?;
    let mut nearest: Option<(u64, u32, u32)> = None;
    endpoints(read, |read, at, class| {
        if read(at | COMMAND) & MEMORY == 0 {
            return;
        }
        let mut n = 0;
        while n < BARS {
            let low = read(at | (FIRST_BAR + n * 4));
            let wide = low & 0b111 == 0b100;
            let high = if wide && n + 1 < BARS { read(at | (FIRST_BAR + n * 4 + 4)) } else { 0 };
            n += if wide { 2 } else { 1 };
            let base = u64::from(high) << 32 | u64::from(low & !0xF);
            let in_memory = low & 1 == 0 && base != 0;
            if in_memory && base <= fb.0 && nearest.is_none_or(|(b, ..)| base > b) {
                nearest = Some((base, at, class));
            }
        }
    });
    let (base, at, class) = nearest?;
    let most = 1u64 << base.trailing_zeros();
    (class == CLASS_DISPLAY && end - base <= most).then_some(at)
}
