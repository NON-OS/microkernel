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

//! The desktop as it runs with no graphics card: every frame composed by the
//! processor and copied to the plain framebuffer, the copy timed as the
//! frame's flip (desk.rs). The desk is five.rs's five windows with the
//! shell's chrome over all of it, as the shell submits it: a surface the
//! size of the screen, clear but for the menu bar and what is shown on it.
//! Four things a person does: drag the front window, resize it by its
//! corner, step the window switcher (Alt+Tab), whose strip the shell
//! redraws in its chrome, and type in the front window, whose app redraws
//! the line typed in.

use crate::damage::Rect;
use crate::scene::Layer;

use super::desk::Desk;
use super::five::{desk_of, step_of, window, Kind};
use super::scenes::cell;

/// The windows open, as five.rs's desk.
pub const WINDOWS: u32 = 5;
/// The shell's chrome: its pid and surface (five.rs uses 1, 2 and 3).
const CHROME: (u32, u64) = (1, 4);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// The front window dragged, the pointer with it.
    Drag,
    /// The front window resized by its corner, its app drawing each size.
    Resize,
    /// Alt+Tab pressed and pressed again: the strip redrawn, its ring on the
    /// next card.
    Switch,
    /// A key typed in the front window: the line it is on redrawn.
    Type,
}

impl Act {
    pub const ALL: [Act; 4] = [Act::Drag, Act::Resize, Act::Switch, Act::Type];

    pub fn name(self) -> &'static str {
        match self {
            Act::Drag => "drag",
            Act::Resize => "resize",
            Act::Switch => "switcher",
            Act::Type => "typing",
        }
    }
}

/// The strip the switcher draws in the middle of the screen: five cards,
/// as wide as half the screen.
pub fn strip(width: u32, height: u32) -> Rect {
    let (w, h) = (width / 2, height / 6);
    Rect { x: (width - w) / 2, y: (height - h) / 2, width: w, height: h }
}

/// The line the front window's app redraws as a key is typed: the width of
/// the window less its margins, a cell high, a few lines down.
pub fn line(width: u32, height: u32) -> Rect {
    let win = window(width, height, WINDOWS - 1);
    let (cw, ch) = cell(height);
    Rect { x: win.x + cw, y: win.y + 6 * ch, width: win.width - 2 * cw, height: ch }
}

/// The desk at rest, with or without the shell's chrome over it.
pub fn desk(width: u32, height: u32, chrome: bool) -> Desk {
    let mut d = desk_of(width, height, WINDOWS);
    if chrome {
        let bar = height / 30;
        d.kernel.register(CHROME.1, width, height, move |x, y| match y < bar {
            true => 0xF018_1C24 | (x & 0x07),
            false => 0,
        });
        let screen = Rect { x: 0, y: 0, width, height };
        d.submit(layer(CHROME, screen, 4));
        d.scene.drew(CHROME.0, |l| l.surface_handle == CHROME.1, |_| true);
    }
    d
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

/* Paint `r` of surface `handle`, whose rows are `stride` wide and whose
 * corner sits at `at` on the screen, with `px` of each screen point. */
fn paint(
    d: &mut Desk,
    handle: u64,
    stride: u32,
    at: (u32, u32),
    r: Rect,
    px: impl Fn(u32, u32) -> u32,
) {
    if let Some(buf) = d.kernel.pixels(handle) {
        for y in r.y..r.y + r.height {
            let row = ((y - at.1) * stride + r.x - at.0) as usize;
            for (i, p) in buf[row..row + r.width as usize].iter_mut().enumerate() {
                *p = px(r.x + i as u32, y);
            }
        }
    }
    d.damage.accumulate(r);
}

/// What the person and the apps do before frame `i`.
pub fn step(d: &mut Desk, act: Act, i: u32) {
    let (w, h) = (d.width, d.height);
    match act {
        Act::Drag => step_of(d, Kind::DragFront, i, WINDOWS),
        Act::Resize => step_of(d, Kind::Resize, i, WINDOWS),
        Act::Switch => {
            // The strip's panel, its cards, and the ring on card i % 5.
            let s = strip(w, h);
            let card = s.width / WINDOWS;
            let ring = s.x + (i % WINDOWS) * card;
            paint(d, CHROME.1, w, (0, 0), s, |x, y| {
                let edge =
                    x == s.x || y == s.y || x + 1 == s.x + s.width || y + 1 == s.y + s.height;
                let lit = x >= ring && x < ring + card;
                match (edge, lit) {
                    (true, _) => 0xFF50_5562,
                    (_, true) => 0xF040_80C0 ^ ((x ^ y) & 0x0F),
                    _ => 0xE820_2430 ^ ((x ^ y) & 0x07),
                }
            });
        }
        Act::Type => {
            let win = window(w, h, WINDOWS - 1);
            let l = line(w, h);
            let (cw, _) = cell(h);
            // The line as typed so far: i + 1 glyph cells, the rest ground.
            let typed = l.x + ((i % (l.width / cw)) + 1) * cw;
            paint(d, 10 + u64::from(WINDOWS - 1), win.width, (win.x, win.y), l, |x, y| {
                match x < typed {
                    true => 0xFF00_0000 | (((x * 7) ^ (y * 13)) & 0xFF) << 8,
                    false => 0xFFF0_F0F0,
                }
            });
        }
    }
}
