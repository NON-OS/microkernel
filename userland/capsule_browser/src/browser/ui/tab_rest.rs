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

//! When a tab out of view is unloaded to save memory, and which one.
//!
//! A tab keeps its page (the DOM, its styles and boxes, its script
//! engine) while it is out of view, which is what lets it come back at
//! once. Each such page takes about 6 to 11 MB for 50 KB of HTML and
//! about 40 to 70 MB for 500 KB. When the memory the browser can still
//! take falls below `ROOM_FLOOR`, the tab out of view that was in view
//! longest ago is unloaded: its page is let go, its address, title,
//! group and history are kept, and it loads again when it is shown.
//! The tab in view, a tab still loading and a tab with a file waiting to
//! be saved are never unloaded.

/// Below this much room the browser unloads a tab out of view: enough to
/// lay out a page of about 100 KB of HTML at its peak.
pub const ROOM_FLOOR: u64 = 48 << 20;

/// What the reader is told when a tab that was unloaded is shown again.
pub const UNLOADED: &str = "This tab was unloaded to save memory, so it is loading again.";

/// What the reader is told when no tab can be opened.
pub const FULL: &str = "No more tabs can be opened. Close a tab to open another.";

/// One tab as the choice sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The tab holds a page: a DOM or a laid out document.
    pub kept: bool,
    /// A load or a sub-resource is still on its way.
    pub busy: bool,
    /// A response waits to be saved as a file.
    pub saving: bool,
    /// When the tab was last in view, by a count that only grows.
    pub used: u32,
}

/// The tab to unload with `room` bytes left, `active` in view: the one
/// that was in view longest ago among those holding a page and doing
/// nothing; None with room at or above `ROOM_FLOOR`, or no such tab.
pub fn pick(room: u64, active: usize, tabs: &[Seen]) -> Option<usize> {
    if room >= ROOM_FLOOR {
        return None;
    }
    tabs.iter()
        .enumerate()
        .filter(|&(i, t)| i != active && t.kept && !t.busy && !t.saving)
        .min_by_key(|&(_, t)| t.used)
        .map(|(i, _)| i)
}
