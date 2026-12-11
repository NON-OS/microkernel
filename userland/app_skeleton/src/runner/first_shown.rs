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
//! The first frame of the app said once on the log, when it is shown: at boot
//! if the first paint went up, else when ensure_primed first gets one up.
//! "[APP] <title>: first frame at <w>x<h>" is what a test of the booted
//! image waits for before it takes the picture of the app.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::log_line::{say, shown};

static SAID: AtomicBool = AtomicBool::new(false);

/// Say the first frame of window `title`, `size`, if `primed` and not said.
pub(super) fn first_shown(primed: bool, title: &[u8], size: (u32, u32)) {
    if primed && !SAID.swap(true, Ordering::Relaxed) {
        let _ = say(&shown(title, size));
    }
}
