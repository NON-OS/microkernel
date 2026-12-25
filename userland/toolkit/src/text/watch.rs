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

//! What text a frame cut, for host proofs (feature `text-watch`): every line
//! laid short with an ellipsis (a field showing part of what it holds is one),
//! every run cut short with no mark, every word broken across lines, every
//! run drawn with some of its glyphs past the clip or the surface's edge, and,
//! where a caller names the panel it draws in (`panel`), every run drawn past
//! that panel. A proof paints a frame, takes the record and fails on
//! anything in it, so a label that no longer fits says which one it is.
//!
//! Without the feature every call here is empty and the drawing does not
//! look: a built capsule pays nothing.

/// How a run was cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Laid short with an ellipsis at its end or its start.
    Ellipsis,
    /// Cut short with no mark at all.
    Cut,
    /// A word broken across two lines, with no space in reach to wrap at.
    Broken,
    /// Drawn with glyph coverage past the clip or the surface's edge.
    Clipped,
    /// Drawn past the panel it was drawn in (`panel`), inside the surface.
    Spilled,
}

#[cfg(feature = "text-watch")]
mod on {
    use alloc::string::String;
    use alloc::vec::Vec;
    use core::sync::atomic::{AtomicBool, AtomicI64, Ordering};

    use super::Kind;

    static CUTS: spin::Mutex<Vec<(Kind, String)>> = spin::Mutex::new(Vec::new());
    static DROPPED: AtomicBool = AtomicBool::new(false);
    static SPILLED: AtomicBool = AtomicBool::new(false);
    static PANEL_ON: AtomicBool = AtomicBool::new(false);
    static PANEL: [AtomicI64; 4] = [const { AtomicI64::new(0) }; 4];

    pub fn panel(rect: Option<[i64; 4]>) {
        for (slot, v) in PANEL.iter().zip(rect.unwrap_or_default()) {
            slot.store(v, Ordering::Relaxed);
        }
        PANEL_ON.store(rect.is_some(), Ordering::Release);
    }

    /// The panel named now, to name again after a box drawn inside it.
    pub fn panel_now() -> Option<[i64; 4]> {
        PANEL_ON
            .load(Ordering::Acquire)
            .then(|| [0, 1, 2, 3].map(|i| PANEL[i].load(Ordering::Relaxed)))
    }

    /// A glyph covered (x, y): outside the panel set, it spilled.
    pub fn covered(x: i64, y: i64) {
        if !PANEL_ON.load(Ordering::Acquire) {
            return;
        }
        let [x0, y0, x1, y1] = [0, 1, 2, 3].map(|i| PANEL[i].load(Ordering::Relaxed));
        if x < x0 || y < y0 || x >= x1 || y >= y1 {
            SPILLED.store(true, Ordering::Relaxed);
        }
    }

    pub fn cut(kind: Kind, text: &str) {
        CUTS.lock().push((kind, String::from(text)));
    }

    pub fn take() -> Vec<(Kind, String)> {
        core::mem::take(&mut *CUTS.lock())
    }

    pub fn begin() {
        DROPPED.store(false, Ordering::Relaxed);
        SPILLED.store(false, Ordering::Relaxed);
    }

    pub fn dropped() {
        DROPPED.store(true, Ordering::Relaxed);
    }

    pub fn end(text: &str) {
        if DROPPED.swap(false, Ordering::Relaxed) {
            cut(Kind::Clipped, text);
        }
        if SPILLED.swap(false, Ordering::Relaxed) {
            cut(Kind::Spilled, text);
        }
    }
}

#[cfg(feature = "text-watch")]
pub use on::{begin, covered, cut, dropped, end, panel, panel_now, take};

/// Whether the glyph draws look for coverage they drop.
pub const WATCHING: bool = cfg!(feature = "text-watch");

#[cfg(not(feature = "text-watch"))]
mod off {
    use super::Kind;

    #[inline(always)]
    pub fn cut(_: Kind, _: &str) {}
    #[inline(always)]
    pub fn begin() {}
    #[inline(always)]
    pub fn dropped() {}
    #[inline(always)]
    pub fn end(_: &str) {}
    #[inline(always)]
    pub fn panel(_: Option<[i64; 4]>) {}
    #[inline(always)]
    pub fn covered(_: i64, _: i64) {}
    #[inline(always)]
    pub fn panel_now() -> Option<[i64; 4]> {
        None
    }
}

#[cfg(not(feature = "text-watch"))]
pub use off::{begin, covered, cut, dropped, end, panel, panel_now};
