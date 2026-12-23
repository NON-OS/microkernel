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

//! What a person signs by, in sight whenever the button that signs works:
//! the amount, who receives it and the most it can cost, the fee in it. The
//! three stand still over the buttons while the rest scrolls. In a window
//! too low for that they are drawn first in the content instead, and the
//! button waits until each of their lines has been on the screen.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;
use spin::Mutex;

use super::actions::top;
use crate::wallet::look::ink::{AMBER, DIM, ROW_LINE, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, px, right, text, width, wrapped};
use crate::wallet::look::shapes::rule;
use crate::wallet::look::{pen::broken, scroll};

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Pinned {
    pub amount: String,
    pub to: String,
    /// The most it can cost, the network fee in it.
    pub most: String,
}

const FIRST: &str = "Scroll until you have seen these. The button works after that.";

/// The review last drawn in a window too low for the three to stand still,
/// and which of their lines have been in sight, a bit each.
static SHOWN: Mutex<Option<(Pinned, u32)>> = Mutex::new(None);
static WAITS: Mutex<bool> = Mutex::new(false);

/// Whether the review on show still has a line of the three to be seen.
pub fn waits() -> bool {
    *WAITS.lock()
}

/// A frame begins: nothing waits until a review drawn in it says so.
pub fn begin() {
    *WAITS.lock() = false;
}

/// Whether every one of `lines` lines is among `seen`; more than the bits
/// hold never are.
pub fn all_seen(seen: u32, lines: usize) -> bool {
    lines < 32 && seen & ((1 << lines) - 1) == (1 << lines) - 1
}

impl Pinned {
    fn rows(&self) -> [(&'static str, &str); 3] {
        [("Amount", &self.amount), ("Receiver", &self.to), ("Most it can cost", &self.most)]
    }

    /// The lines at `w` wide: a name and its value on one, or the value in
    /// whole pieces under the name where the two do not fit.
    fn lines(&self, w: u32) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        for (name, value) in self.rows() {
            if width(Kind::Row, name) + px(16) + width(Kind::RowMono, value) <= w {
                out.push((name, String::from(value)));
                continue;
            }
            out.push((name, String::new()));
            out.extend(broken(w, Kind::RowMono, value).into_iter().map(|s| ("", s)));
        }
        out
    }
}

fn step() -> u32 {
    line(Kind::RowMono).max(line(Kind::Row)) + px(6)
}

/// How tall the three stand over the buttons in `c`, or None when that would
/// leave no room to read the rest.
fn height(p: &Pinned, c: Rect) -> Option<u32> {
    let h = p.lines(c.w).len() as u32 * step() + px(14);
    let rest = line(Kind::Title) + 3 * step();
    (top(c).saturating_sub(c.y) >= h + px(20) + rest).then_some(h)
}

fn draw(fb: &mut PaintBuffer, c: Rect, y: u32, lines: &[(&'static str, String)]) {
    for (i, (name, value)) in lines.iter().enumerate() {
        let at = y + i as u32 * step();
        text(fb, c.x, at, Kind::Row, name, DIM);
        right(fb, c.x + c.w, at, Kind::RowMono, value, TEXT);
    }
}

impl Pinned {
    /// The lowest row the content of a review in `c` may be laid out to.
    pub fn bottom(&self, c: Rect) -> u32 {
        top(c).saturating_sub(px(20) + height(self, c).map_or(0, |h| h + px(12)))
    }

    /// Where they cannot stand still, the three from `y` as the first of the
    /// content, each line in sight marked as shown; the y under them.
    pub fn first(&self, fb: &mut PaintBuffer, c: Rect, y: u32) -> u32 {
        if height(self, c).is_some() {
            return y;
        }
        let lines = self.lines(c.w);
        let mut shown = SHOWN.lock();
        let mut seen = shown.as_ref().filter(|(of, _)| of == self).map_or(0, |(_, s)| *s);
        let y = y + wrapped(fb, c.x, y, c.w, Kind::Hint, FIRST, AMBER) + px(8);
        draw(fb, c, y, &lines);
        let up = scroll::shift();
        let (above, under) = (c.y + up, top(c).saturating_sub(px(12)) + up);
        for i in 0..lines.len().min(32) {
            let at = y + i as u32 * step();
            if at >= above && at + step() <= under {
                seen |= 1 << i;
            }
        }
        *WAITS.lock() = !all_seen(seen, lines.len());
        *shown = Some((self.clone(), seen));
        y + lines.len() as u32 * step() + px(12)
    }

    /// End the content and draw the three over the buttons of `c`, still.
    pub fn foot(&self, fb: &mut PaintBuffer, c: Rect) {
        let Some(h) = height(self, c) else { return };
        let y = top(c) - px(12) - h;
        scroll::close(fb, y.saturating_sub(px(8)));
        rule(fb, c.x, y, c.w, ROW_LINE);
        draw(fb, c, y + px(10), &self.lines(c.w));
    }
}
