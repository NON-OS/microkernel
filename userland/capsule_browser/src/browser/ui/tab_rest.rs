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
//! engine and its web fonts) while it is out of view, which is what lets
//! it come back at once; its decoded images it gives back as it leaves
//! the screen and whenever it steps out of view (`image::put_away`), so
//! those go first. Each page takes about 6 to 11 MB for 50 KB of HTML
//! and about 40 to 70 MB for 500 KB; an engine about 0.2 MB with nothing
//! run and up to 32 MB. A tab out of view is unloaded, the one that was
//! in view longest ago, when memory runs short (`Short`): its page is
//! let go, its address, title, group and history are kept, and it loads
//! again when it is shown. The tab in view, a tab still loading and a
//! tab with a file waiting to be saved are never unloaded.

/// Below this much room the browser unloads a tab out of view: enough to
/// lay out a page of about 100 KB of HTML at its peak.
pub const ROOM_FLOOR: u64 = 48 << 20;

/// Below this much room left for the JavaScript of every page together,
/// a tab out of view with a script engine is unloaded: half of what the
/// page in view may take on its own.
pub const SCRIPT_FLOOR: usize = 16 << 20;

/// Below this much room left for the web fonts of every tab together, a
/// tab out of view with fonts is unloaded: two of the largest faces.
pub const FONT_FLOOR: usize = 4 << 20;

/// What the reader is told when a tab that was unloaded is shown again.
pub const UNLOADED: &str = "This tab was unloaded to save memory, so it is loading again.";

/// What the reader is told when no tab can be opened.
pub const FULL: &str = "No more tabs can be opened. Close a tab to open another.";

/// What runs short, and so what a tab unloaded for it must hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Short {
    /// Nothing: no tab is unloaded.
    No,
    /// The memory the browser can still take.
    Memory,
    /// The room left for the JavaScript of every page together.
    Scripts,
    /// The room left for the web fonts of every tab together.
    Fonts,
}

/// What runs short with `room` bytes the browser can still take,
/// `scripts` left for every page's JavaScript and `fonts` for every
/// tab's faces; memory first, then scripts, then fonts.
pub fn short(room: u64, scripts: usize, fonts: usize) -> Short {
    if room < ROOM_FLOOR {
        Short::Memory
    } else if scripts < SCRIPT_FLOOR {
        Short::Scripts
    } else if fonts < FONT_FLOOR {
        Short::Fonts
    } else {
        Short::No
    }
}

/// One tab as the choice sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The tab holds a page: a DOM or a laid out document.
    pub kept: bool,
    /// The page has a script engine.
    pub engine: bool,
    /// The page has web fonts.
    pub faces: bool,
    /// A load or a sub-resource is still on its way.
    pub busy: bool,
    /// A response waits to be saved as a file.
    pub saving: bool,
    /// When the tab was last in view, by a count that only grows.
    pub used: u32,
}

/// The tab to unload when `short` runs short, `active` in view: the one
/// that was in view longest ago among those doing nothing that hold what
/// is short; None when nothing is, or no such tab.
pub fn pick(short: Short, active: usize, tabs: &[Seen]) -> Option<usize> {
    let holds = |t: &Seen| match short {
        Short::No => false,
        Short::Memory => t.kept,
        Short::Scripts => t.engine,
        Short::Fonts => t.faces,
    };
    tabs.iter()
        .enumerate()
        .filter(|&(i, t)| i != active && holds(t) && !t.busy && !t.saving)
        .min_by_key(|&(_, t)| t.used)
        .map(|(i, _)| i)
}
