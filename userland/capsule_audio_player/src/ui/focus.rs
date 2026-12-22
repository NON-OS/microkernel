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

//! The keyboard's way to every control. Tab moves the focus to the next
//! control in reading order and Shift+Tab to the one before; Enter acts on
//! it as a click at its middle does. The sliders are left out, since the
//! arrows already seek and set the volume.

extern crate alloc;

use alloc::vec::Vec;
use nonos_toolkit::widgets::Tabs;

use super::geometry::{page, shell, Rect};
use super::screen::lib_geom::tabs_rect;
use super::shown::Shown;
use super::target::{Key, Target};
use super::targets::targets;
use super::view::{View, LIB_TABS};

/// Where `t` comes in the walk: the sidebar, the top bar, the page, the
/// rail, then the bar. None for a slider.
fn rank(t: Target) -> Option<u8> {
    Some(match t {
        Target::Bar(Key::Seek | Key::Volume) | Target::Rail(Key::Seek | Key::Volume) => {
            return None
        }
        Target::Volume => return None,
        Target::Nav(_) => 0,
        Target::Field | Target::Clear => 1,
        Target::Rail(_) | Target::Queue(_) => 3,
        Target::Bar(_) => 4,
        _ => 2,
    })
}

/// The controls Tab steps through and the box each is drawn in, each part
/// of the window read top to bottom and left to right.
pub fn walk(s: &Shown) -> Vec<(Target, Rect)> {
    let mut out: Vec<_> = targets(s).into_iter().filter(|&(t, _)| rank(t).is_some()).collect();
    if s.view == View::Library {
        let (strip, tabs) =
            (tabs_rect(page(&shell(s.dims.0, s.dims.1))).tk(), Tabs::new(&LIB_TABS, 0));
        for i in 0..LIB_TABS.len() {
            if let Some(b) = tabs.tab(strip, i) {
                out.push((
                    Target::Tab(i),
                    Rect::new(b.x as i32, b.y as i32, b.w as i32, b.h as i32),
                ));
            }
        }
    }
    out.sort_by_key(|&(t, r)| (rank(t), r.y, r.x));
    out
}

/// The control after `now`, or before it when `back`; the first or the last
/// when `now` is not on show. None when nothing is.
pub fn step(s: &Shown, now: Option<Target>, back: bool) -> Option<Target> {
    let w = walk(s);
    let n = w.len();
    let at = now.and_then(|f| w.iter().position(|&(t, _)| t == f));
    let i = match (at, back) {
        _ if n == 0 => return None,
        (None, false) => 0,
        (None, true) => n - 1,
        (Some(i), false) => (i + 1) % n,
        (Some(i), true) => (i + n - 1) % n,
    };
    Some(w[i].0)
}

/// The box the focus `f` is drawn in, when it is on show.
pub fn placed(s: &Shown, f: Option<Target>) -> Option<Rect> {
    let f = f?;
    walk(s).into_iter().find(|&(t, _)| t == f).map(|(_, r)| r)
}
