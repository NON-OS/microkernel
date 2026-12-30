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

//! Screen order, phase boundaries, and review edit targets.

pub const KEYBOARD: u8 = 0;
pub const TIME_ZONE: u8 = 1;
pub const NAME: u8 = 2;
pub const HOST: u8 = 3;
pub const LOCK: u8 = 4;
pub const MODE: u8 = 5;
pub const NETWORK: u8 = 6;
pub const ROUTE: u8 = 7;
pub const PRIVACY: u8 = 8;
pub const APPEARANCE: u8 = 9;
pub const QWEN: u8 = 10;
pub const APPS: u8 = 11;
pub const LOCAL_SOFTWARE: u8 = 12;
pub const REVIEW: u8 = 13;
pub const DONE: u8 = 14;

/// Rail labels in screen order.
pub const PHASE_NAMES: [&str; 6] =
    ["Keyboard and time", "You", "Mode and network", "Privacy", "Desktop", "Review"];

/// The index of the phase that contains this screen.
pub const fn phase(step: u8) -> usize {
    match step {
        KEYBOARD..=TIME_ZONE => 0,
        NAME..=LOCK => 1,
        MODE..=ROUTE => 2,
        PRIVACY => 3,
        APPEARANCE..=LOCAL_SOFTWARE => 4,
        _ => 5,
    }
}

/// The screens the numbered review lines open, in the order the lines are
/// read from the top.
const REVIEW_TARGETS: [u8; 9] =
    [KEYBOARD, TIME_ZONE, NAME, HOST, MODE, NETWORK, APPEARANCE, QWEN, LOCAL_SOFTWARE];

/// Get the screen named by a review digit, if the key is one of its shortcuts.
pub fn review_target(code: u32) -> Option<u8> {
    let index = code.checked_sub(u32::from(b'1'))?;
    REVIEW_TARGETS.get(index as usize).copied()
}
