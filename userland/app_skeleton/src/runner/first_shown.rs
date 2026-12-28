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
//! The first frame of a window said once on the log, when it is shown: as
//! it opens if the first paint went up, else when ensure_primed first gets
//! one up. An app kept after its window closed opens the next window in the
//! same process, and that window says its own first frame.
//! "[APP] <title>: first frame at <w>x<h>" is what a test of the booted
//! image waits for before it takes the picture of the app.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::log_line::{say, shown};

/// Whether the window open now has said its first frame.
pub struct Said(AtomicBool);

impl Said {
    pub const fn new() -> Self {
        Said(AtomicBool::new(false))
    }
    /// A window opened: its first frame is still to be said.
    pub fn opened(&self) {
        self.0.store(false, Ordering::Relaxed);
    }
    /// Whether to say it now: a frame is up, and this window has not.
    pub fn due(&self, primed: bool) -> bool {
        primed && !self.0.swap(true, Ordering::Relaxed)
    }
}

static SAID: Said = Said::new();

pub(super) fn window_opened() {
    SAID.opened();
}

/// Say the first frame of window `title`, `size`, if `primed` and not said.
pub(super) fn first_shown(primed: bool, title: &[u8], size: (u32, u32)) {
    if SAID.due(primed) {
        let _ = say(&shown(title, size));
    }
}
