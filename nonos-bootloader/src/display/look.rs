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

//! How the screens draw for the person at them: larger text, high contrast,
//! and still motion, each a bit of one byte the firmware keeps between boots
//! (boot_entry/look.rs). The screens read it; it never changes a check.

use core::sync::atomic::{AtomicU8, Ordering};

/// Every length and face half as large again.
pub const LARGE: u8 = 1;
/// White on black from the high contrast set, with the one light kept.
pub const CONTRAST: u8 = 2;
/// No motion: every screen drawn settled.
pub const STILL: u8 = 4;
const ALL: u8 = LARGE | CONTRAST | STILL;

static LOOK: AtomicU8 = AtomicU8::new(0);

pub fn look() -> u8 {
    LOOK.load(Ordering::Relaxed)
}

/// Take `v`, ignoring bits no screen knows.
pub fn set_look(v: u8) {
    LOOK.store(v & ALL, Ordering::Relaxed);
}

/// Flip `bit` and return the look that results.
pub fn toggle(bit: u8) -> u8 {
    set_look(look() ^ bit);
    look()
}

pub fn large() -> bool {
    look() & LARGE != 0
}

pub fn contrast() -> bool {
    look() & CONTRAST != 0
}

pub fn still() -> bool {
    look() & STILL != 0
}
