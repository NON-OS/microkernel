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

//! The input words of the peer_pin target, and the pages a pin shape may
//! take as the target works them out apart from the rule.

use crate::pin_rule::{PinShape, PAGE};

/// Word `i` of the input, zero past its end.
pub fn word(b: &[u8], i: usize) -> u64 {
    let mut w = [0u8; 8];
    for (k, x) in w.iter_mut().enumerate() {
        *x = b.get(i * 8 + k).copied().unwrap_or(0);
    }
    u64::from_le_bytes(w)
}

/// The pages a shape takes, worked out apart from the rule: page aligned,
/// not empty, rows that fit, a stride that holds a row and a length that
/// holds every row, below the end of user memory and no more pages than asked.
pub fn allowed(s: PinShape, user_end: u64, max_pages: usize) -> Option<usize> {
    let (len, end) = (u128::from(s.byte_len), u128::from(s.addr) + u128::from(s.byte_len));
    let row = u128::from(s.width) * 4;
    let ok = s.addr % PAGE == 0
        && s.byte_len != 0
        && s.width != 0
        && s.height != 0
        && row <= u128::from(u32::MAX)
        && u128::from(s.stride) >= row
        && u128::from(s.stride) * u128::from(s.height) <= len
        && end <= u128::from(user_end);
    let pages = len.div_ceil(u128::from(PAGE));
    (ok && pages <= max_pages as u128).then_some(pages as usize)
}
