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

//! A desk with five windows open, or as many as asked (`desk_of`): the
//! wallpaper, the shell's menu bar along the top, the windows cascaded down
//! from the left, each half the screen, and the dock. Each window drew all of itself before it was shown, as an
//! app's first frame does, so the compositor reads whether it is opaque. The
//! scenes are what a person does among them: drag the front window, drag
//! the one at the back, resize the front one, scroll it, a caret in it,
//! raise each window in turn, and move the pointer over them.

use crate::damage::Rect;
use crate::scene::Layer;
use crate::scene_raise::raise_by_pid;

use super::desk::Desk;
use super::scenes::{cell, move_cursor};

/// How many windows the desk has open.
pub const WINDOWS: u32 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The front window dragged across the others, the pointer with it.
    DragFront,
    /// The window at the back dragged, under the others.
    DragBack,
    /// The front window resized by its corner, its app drawing each size
    /// into a buffer of its own, the pointer with the corner.
    Resize,
    /// The front window's content scrolled: all of it redrawn.
    Scroll,
    /// A caret blinking in the front window.
    Caret,
    /// A click on each window in turn, raised to the front.
    Raise,
    /// The pointer moved over the windows.
    Cursor,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::DragFront,
        Kind::DragBack,
        Kind::Resize,
        Kind::Scroll,
        Kind::Caret,
        Kind::Raise,
        Kind::Cursor,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::DragFront => "drag front",
            Kind::DragBack => "drag back",
            Kind::Resize => "resize",
            Kind::Scroll => "scroll",
            Kind::Caret => "caret",
            Kind::Raise => "raise",
            Kind::Cursor => "cursor",
        }
    }
}

const WALL: (u32, u64) = (1, 1);
const BAR: (u32, u64) = (1, 2);
const DOCK: (u32, u64) = (1, 3);
/// The two buffers the front window's app draws its sizes into, resized.
const RESIZED: u64 = 900;

/// Window `i`'s owner and surface: one app to a window.
fn who(i: u32) -> (u32, u64) {
    (10 + i, 10 + u64::from(i))
}

fn layer(who: (u32, u64), r: Rect, z: u32) -> Layer {
    Layer {
        owner_pid: who.0,
        surface_handle: who.1,
        x: r.x,
        y: r.y,
        width: r.width,
        height: r.height,
        z,
        stack: 0,
        in_use: true,
        window_id: 0,
        keyed: false,
        miss_count: 0,
        cursor: None,
        content: Default::default(),
        opaque: false,
        unread: false,
        curtain: false,
        watch: Default::default(),
    }
}

/// Window `i`, 0 at the back: half the screen, each a sixteenth further
/// right and down than the one under it, the cascade starting again after
/// six so a desk of more windows stays on the screen.
pub fn window(width: u32, height: u32, i: u32) -> Rect {
    let (dx, dy, k) = (width / 16, height / 16, i % 6);
    Rect { x: dx + k * dx, y: height / 12 + k * dy, width: width / 2, height: height / 2 }
}

fn window_px(i: u32) -> impl Fn(u32, u32) -> u32 {
    move |x, y| 0xFF00_0000 | (0x30 * i) << 16 | ((x ^ y) & 0xFF) << 8 | 0xC0
}

/// The desk at rest, before its first frame: the windows at the back first.
pub fn desk(width: u32, height: u32) -> Desk {
    desk_of(width, height, WINDOWS)
}

/// The same with `n` windows open.
pub fn desk_of(width: u32, height: u32, n: u32) -> Desk {
    let mut d = Desk::new(width, height);
    let screen = Rect { x: 0, y: 0, width, height };
    d.kernel.register(WALL.1, width, height, |x, y| 0xFF00_0000 | (x & 0xFF) << 16 | (y & 0xFF));
    d.submit(layer(WALL, screen, 0));
    d.scene.drew(WALL.0, |l| l.surface_handle == WALL.1, |_| true);
    for i in 0..n {
        let r = window(width, height, i);
        d.kernel.register(who(i).1, r.width, r.height, window_px(i));
        d.submit(layer(who(i), r, 2));
        d.scene.drew(who(i).0, |_| true, |_| true);
    }
    let bar = Rect { x: 0, y: 0, width, height: height / 30 };
    d.kernel.register(BAR.1, bar.width, bar.height, |x, _| 0xF018_1C24 | (x & 0x07));
    d.submit(layer(BAR, bar, 3));
    let dock =
        Rect { x: width / 4, y: height - height / 16, width: width / 2, height: height / 16 };
    d.kernel.register(DOCK.1, dock.width, dock.height, |x, _| 0x8020_3040 | (x & 0x3F));
    d.submit(layer(DOCK, dock, 3));
    d.cursor = Some((width / 2, height / 2));
    d
}

/// What the person and the apps do before frame `i`.
pub fn step(d: &mut Desk, kind: Kind, i: u32) {
    step_of(d, kind, i, WINDOWS);
}

/// The same on a desk of `n` windows; in the raise scene the window raised
/// `i` frames into the run is window `i` of the `n`, back first.
pub fn step_of(d: &mut Desk, kind: Kind, i: u32, n: u32) {
    let (w, h) = (d.width, d.height);
    let front = n.max(1) - 1;
    match kind {
        Kind::DragFront | Kind::DragBack => {
            let n = if kind == Kind::DragFront { front } else { 0 };
            let base = window(w, h, n);
            let (dx, dy) = ((w / 240).max(1), (h / 270).max(1));
            let room = (w - base.width - base.x, h - base.height - base.y);
            let at = Rect { x: base.x + (i * dx) % room.0, y: base.y + (i * dy) % room.1, ..base };
            d.submit(layer(who(n), at, 2));
            move_cursor(d, (at.x + 40, at.y + 10));
        }
        Kind::Resize => {
            let base = window(w, h, front);
            let (dx, dy) = ((w / 240).max(1), (h / 270).max(1));
            let room = ((w - base.x) / 2, (h - base.y) / 2);
            let grow = (i * dx % room.0, i * dy % room.1);
            let at =
                Rect { width: base.width / 2 + grow.0, height: base.height / 2 + grow.1, ..base };
            // Two buffers in turn, as an app keeps one on screen while it
            // draws the next size into the other.
            let handle = RESIZED + u64::from(i % 2);
            d.kernel.register(handle, at.width, at.height, window_px(front));
            d.submit(layer((who(front).0, handle), at, 2));
            move_cursor(d, (at.x + at.width - 4, at.y + at.height - 4));
        }
        Kind::Scroll => {
            let win = window(w, h, front);
            let (_, ch) = cell(h);
            if let Some(px) = d.kernel.pixels(who(front).1) {
                px.rotate_left((ch * win.width) as usize);
            }
            d.damage.accumulate(win);
        }
        Kind::Caret => {
            let win = window(w, h, front);
            let (cw, ch) = cell(h);
            let c = Rect { x: win.x + 10 * cw, y: win.y + 4 * ch, width: cw, height: ch };
            let v = if i.is_multiple_of(2) { 0xFF00_0000 } else { 0xFFE0_E0E0 };
            if let Some(px) = d.kernel.pixels(who(front).1) {
                for y in c.y - win.y..c.y - win.y + c.height {
                    let row = (y * win.width + c.x - win.x) as usize;
                    px[row..row + c.width as usize].fill(v);
                }
            }
            d.damage.accumulate(c);
        }
        Kind::Raise => {
            let n = i % n.max(1);
            let win = d.scene.layers().find(|l| l.owner_pid == who(n).0).map(|l| Rect {
                x: l.x,
                y: l.y,
                width: l.width,
                height: l.height,
            });
            if let Some(win) = win {
                move_cursor(d, (win.x + 20, win.y + 20));
            }
            if let Some(r) = raise_by_pid(&mut d.scene, who(n).0) {
                d.damage.accumulate(r);
            }
        }
        Kind::Cursor => {
            let (dx, dy) = ((w / 240).max(1), (h / 270).max(1));
            move_cursor(d, ((i * dx) % w, (h / 4 + i * dy) % h));
        }
    }
}
