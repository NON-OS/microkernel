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

//! Moving through a list of choices by key, the layout list among them: the
//! arrows, Home and End, j and k, or a digit. Pure over the key codes of the
//! module it sits in, so a driver's proofs can mount it and see a key they
//! post move the list.

use super::{KEY_DOWN, KEY_END, KEY_HOME, KEY_UP};

/// Move `sel` through a list of `len` choices for the key `code`; whether
/// the key is one that moves through a list.
pub fn moved(sel: &mut u8, len: u8, code: u32) -> bool {
    match code {
        KEY_UP | 0x6B => *sel = sel.saturating_sub(1),
        KEY_DOWN | 0x6A => {
            if *sel + 1 < len {
                *sel += 1;
            }
        }
        KEY_HOME => *sel = 0,
        KEY_END => *sel = len.saturating_sub(1),
        0x31..=0x39 => {
            let i = (code - 0x31) as u8;
            if i < len {
                *sel = i;
            }
        }
        _ => return false,
    }
    true
}
