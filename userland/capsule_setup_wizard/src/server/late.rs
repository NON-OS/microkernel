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

//! A store that had not loaded when setup began, asked again while setup
//! runs. Answers it brings while screen 1 is shown stand, as they would have
//! had it loaded in time; past screen 1 the person is already answering,
//! and what they choose replaces them at the review.

use super::order::KEYBOARD;
use super::say::say;
use crate::state::Context;

/// Ask the store once. True when screen 1 should be drawn again.
pub fn poll(ctx: &mut Context) -> bool {
    let Some(kept) = crate::keep::late_loaded() else { return false };
    ctx.store_late = false;
    let (start, line) = landed(kept, ctx.step);
    say(line);
    ctx.late_kept = start;
    true
}

/// What a late store that has loaded comes to, by what it keeps and the
/// step shown: the apps to start the desktop with, when its answers stand,
/// and the line said.
pub fn landed(kept: Option<u8>, step: u8) -> (Option<u8>, &'static [u8]) {
    match kept {
        Some(apps_off) if step == KEYBOARD => (
            Some(apps_off),
            b"[SETUP] the store has loaded with answers an earlier boot kept; they stand\n",
        ),
        Some(_) => (
            None,
            b"[SETUP] the store has loaded; the answers given now replace those an earlier boot kept\n",
        ),
        None => (None, b"[SETUP] the store has loaded; no earlier boot kept answers\n"),
    }
}
