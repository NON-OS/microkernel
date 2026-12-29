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

//! Who has the panel: the boot log of a bring-up build until the first frame
//! of userspace, then the desktop, over which only a fatal line is drawn.

use super::state::{DISPLAY_ENABLED, HAS_SCREEN, LOG_Y, MIN_LOG_Y, YIELDED};
use core::sync::atomic::Ordering;

/// Whether the boot log is being drawn on the framebuffer: only in a
/// NONOS_FBCONSOLE=1 bring-up build, and not once the display was handed on.
pub fn on_screen() -> bool {
    DISPLAY_ENABLED.load(Ordering::Acquire) && !YIELDED.load(Ordering::Acquire)
}

/// Whether the log draws on the panel now; until it does, the panel console
/// of a NONOS loader keeps the screen.
pub fn has_screen() -> bool {
    on_screen() && HAS_SCREEN.load(Ordering::Acquire)
}

/// Whether a fatal line is drawn: over the desktop as well, since with no
/// serial in reach it is the only word on why the machine stopped.
pub(super) fn draws_fatal() -> bool {
    DISPLAY_ENABLED.load(Ordering::Acquire) && HAS_SCREEN.load(Ordering::Acquire)
}

/// Userspace draws the panel from here: the log stops, or its lines would
/// cover the desktop and its scroll move it. A fatal line starts at the top.
pub fn yield_screen() {
    if has_screen() && !YIELDED.swap(true, Ordering::AcqRel) {
        LOG_Y.store(MIN_LOG_Y.load(Ordering::Relaxed), Ordering::Relaxed);
    }
}

pub fn disable_display() {
    DISPLAY_ENABLED.store(false, Ordering::Release);
}
