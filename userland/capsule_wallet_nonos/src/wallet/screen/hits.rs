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

//! Where the last painted screen put the things that can be pressed. The
//! same pass that draws them writes them here, so a click is tested against
//! exactly what the person saw.

use alloc::vec::Vec;
use spin::Mutex;

use nonos_toolkit::widgets::Rect;

#[path = "hits_press.rs"]
mod press;
pub use press::Press;

type Controls = Vec<(Press, Rect)>;
static HITS: Mutex<Option<Controls>> = Mutex::new(Some(Vec::new()));

/// Begin a frame with no controls, retaining the previous allocation when available.
pub fn clear() {
    HITS.lock().get_or_insert_with(Vec::new).clear();
}

/// Register a painted control. If its storage cannot grow, refuse the entire frame.
pub fn put(what: Press, at: Rect) {
    let mut hits = HITS.lock();
    if let Some(items) = hits.as_mut() {
        if items.try_reserve(1).is_ok() {
            items.push((what, at));
        } else {
            *hits = None;
        }
    }
}

/// Whether the last paint could register all of its controls.
pub fn complete() -> bool {
    HITS.lock().is_some()
}

/// Return the number of registered controls in paint order.
pub fn count() -> usize {
    HITS.lock().as_ref().map_or(0, Vec::len)
}

/// Return the action and rectangle at a keyboard focus index.
pub fn nth(i: usize) -> Option<(Press, Rect)> {
    HITS.lock().as_ref()?.get(i).copied()
}

/// Return the first painted control containing the pointer.
pub fn at(x: u32, y: u32) -> Option<Press> {
    HITS.lock().as_ref()?.iter().find(|(_, r)| r.contains(x, y)).map(|(p, _)| *p)
}

static SCROLL: Mutex<(u32, u32)> = Mutex::new((0, 0));

/// How far the screen on show may scroll: where its content ended, less the
/// room above the fixed foot. Written by the screen as it paints.
pub fn reach(content_end: u32, scroll: u32, content_bottom: u32) {
    *SCROLL.lock() =
        (content_end.saturating_add(scroll).saturating_sub(content_bottom), content_bottom);
}

pub fn limit() -> u32 {
    SCROLL.lock().0
}

/// The scroll limit and the first row occupied by the fixed footer.
pub fn scroll_bounds() -> (u32, u32) {
    *SCROLL.lock()
}
