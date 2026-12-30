// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Kernel setup on the die: the sections at the left, the options of the one
//! open, the option under the cursor on a solid bar with what it means, and
//! a question in their place when a choice has to be confirmed.

use super::super::canvas::{Canvas, Paint};
use super::super::face::Face;
use super::super::scene::{Cover, Shade};
use super::super::setup::{Cursor, Kind, Row, Source};
use super::{Key, Sheet, AMBER, CYAN, INK, PAPER, WHITE};

/// The keys of a section that changes: S saves on every keyboard, where F10
/// on many laptops is a media key without Fn; F10 still saves. Esc starts
/// without saving (setup/keys.rs).
pub const OPTIONS: [Key<'static>; 6] = [
    (b"\x18\x19", b"Option"),
    (b"\x11\x10", b"Change"),
    (b"Tab", b"Section"),
    (b"U", b"Undo"),
    (b"S", b"Save and start"),
    (b"Esc", b"Start without saving"),
];
/// A section that is only read.
pub const READ: [Key<'static>; 3] =
    [(b"Tab", b"Section"), (b"S", b"Save and start"), (b"Esc", b"Start without saving")];

pub const SHADES: [Shade; 2] =
    [Shade::Left(&[(0, 940), (1210, 950), (1478, 200), (1670, 0)]), Shade::Foot(194, 880)];

/// The options, and how far the bar reaches past them.
const COLUMN: i32 = 800;
const BLEED: i32 = 28;

pub fn cover(s: &Sheet) -> Cover {
    Cover::new(s.w, s.h, 1000)
}

/// A question asked in place of the options.
#[derive(Clone, Copy)]
pub struct Ask<'a> {
    pub title: &'a [u8],
    pub text: &'a [u8],
    /// What is about to change: the option, its value now, its value next.
    pub changes: &'a [(&'a [u8], &'a [u8], &'a [u8])],
}

/// What stands around the options.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub at: Cursor,
    pub ask: Option<Ask<'a>>,
    /// The keys that work now.
    pub keys: &'a [Key<'a>],
    /// One line at the foot: what the last key did, or what saving means.
    pub note: &'a [u8],
    /// Whole seconds before the screen decides by itself, when it is counting.
    pub seconds: &'a [u8],
}

pub fn draw(c: &mut Canvas<'_>, s: &Sheet, src: &impl Source, v: &View<'_>) {
    s.logo(c);
    let (uw, uh) = s.units();
    let up = (1080 - uh).max(0);
    let x = s.margin() + s.px(308.min(uw * 21 / 100));
    let w = s.px(COLUMN).min(s.w - s.margin() - s.px(BLEED) - x);
    let title_y = s.px(190 - up / 4).max(s.logo_foot() + s.px(16));
    let end = s.foot_top() - s.px(12);

    let sections = src.sections() as i32;
    let nav_y = title_y + s.px(16);
    let pitch = ((end - nav_y) / sections.max(1)).min(s.px(62));
    for i in 0..src.sections() {
        let open = i == v.at.section;
        let t = s.face(if open { Face::Select } else { Face::Text }, 26, 0);
        let p = if open { s.paint(CYAN, 1000) } else { s.paint(PAPER, 600) };
        t.draw(c, s.margin(), t.baseline(nav_y + i as i32 * pitch, pitch), src.section(i), p);
    }

    let big = s.face(Face::Strong, 76, -30);
    let name = match &v.ask {
        Some(a) => a.title,
        None if sections > 0 => src.section(v.at.section.min(src.sections() - 1)),
        None => b"",
    };
    /* A question can be longer than the name of a section. */
    let size = (30..=76).rev().step_by(2).find(|&u| s.face(Face::Strong, u, -30).width(name) <= w);
    let t = s.face(Face::Strong, size.unwrap_or(30), -30);
    t.draw(c, x, big.baseline(title_y, s.px(82)), name, s.paint(PAPER, 1000));

    let top = title_y + s.px(122);
    match &v.ask {
        Some(a) => ask(c, s, a, (x, top, w), end),
        None => options(c, s, src, &v.at, (x, top, w), end),
    }
    s.foot(c, v.keys, v.note, v.seconds);
}

/// The sentence under a row: for a locked one why it is locked.
fn under<'a>(r: &Row<'a>, selected: bool) -> &'a [u8] {
    match r.lock {
        Some(why) => why,
        None if selected => r.help,
        None => b"",
    }
}

/// The square of a check, as on the screen of the checks, and its room.
const MARK: i32 = 14;
const MARK_ROOM: i32 = MARK + 18;

/// How high row `r` stands.
fn high(s: &Sheet, r: &Row<'_>, selected: bool, w: i32) -> i32 {
    let small = s.face(Face::Text, 20, 0);
    let lines = small.lines(under(r, selected), w, |_, _| {});
    let gap = if lines > 0 { s.px(4) } else { 0 };
    s.px(if selected { 74 } else { 71 }) + gap + lines * s.px(28)
}

/// Whether row `i` stands on the bar: the one under the cursor, unless its
/// section has nothing to choose and is only read.
fn marked(src: &impl Source, at: &Cursor, i: usize) -> bool {
    i == at.row && at.can_change(src)
}

/// The rows from `first` on, as many as end above `end`.
fn shown(
    s: &Sheet,
    src: &impl Source,
    at: &Cursor,
    first: usize,
    (y, w, end): (i32, i32, i32),
) -> usize {
    let mut y = y;
    (first..src.rows(at.section))
        .take_while(|&i| {
            y += high(s, &src.row(at.section, i), marked(src, at, i), w);
            y <= end
        })
        .count()
}

fn options(
    c: &mut Canvas<'_>,
    s: &Sheet,
    src: &impl Source,
    at: &Cursor,
    (x, top, w): (i32, i32, i32),
    end: i32,
) {
    /* The first row that leaves the one under the cursor whole on screen. */
    let first =
        (0..=at.row).find(|&f| f + shown(s, src, at, f, (top, w, end)) > at.row).unwrap_or(at.row);
    let count = shown(s, src, at, first, (top, w, end)).max(1);
    let rows = src.rows(at.section);
    /* The values stay in one column when some of them carry a mark. */
    let checks = (0..rows).any(|i| matches!(src.row(at.section, i).kind, Kind::Checked(_)));
    let mut y = top;
    for i in (first..rows).take(count) {
        let r = src.row(at.section, i);
        let on = marked(src, at, i);
        let h = high(s, &r, on, w);
        if on {
            c.rect((x - s.px(BLEED), y, w + 2 * s.px(BLEED), h), s.paint(CYAN, 1000));
        } else if i == 0 || !marked(src, at, i - 1) {
            c.rect((x, y, w, 1), s.paint(PAPER, 140));
        }
        row(c, s, &r, on, (x, y, w), if checks { s.px(MARK_ROOM) } else { 0 });
        y += h;
    }
    /* More rows than fit: a rail beside them shows which part this is. */
    if rows > count {
        let (rail, long) = (x + w + s.px(BLEED) + s.px(10), y - top);
        c.rect((rail, top, s.px(3), long), s.paint(PAPER, 140));
        let (from, part) = (long * first as i32 / rows as i32, long * count as i32 / rows as i32);
        c.rect((rail, top + from, s.px(3), part), s.paint(PAPER, 620));
    }
}

fn row(
    c: &mut Canvas<'_>,
    s: &Sheet,
    r: &Row<'_>,
    on: bool,
    (x, y, w): (i32, i32, i32),
    aside: i32,
) {
    let t = s.face(if on { Face::Select } else { Face::Entry }, 27, 0);
    let small = s.face(Face::Text, 20, 0);
    let ink = |thousandths: u32| -> Paint {
        s.paint(if on { INK } else { PAPER }, if on { 1000 } else { thousandths })
    };
    /* What this boot read is there to be read, not an option out of reach. */
    let dim = r.lock.is_some() && r.kind == Kind::Option;
    let main = ink(if dim { 620 } else { 1000 });
    let y = y + s.px(if on { 20 } else { 18 });
    let base = t.baseline(y, s.px(34));
    let nw = t.draw(c, x, base, r.name, main);
    /* A value that can change stands between the marks of the two keys. */
    let value = match (on, r.lock) {
        (true, None) => [b"\x8B  ", r.value, b"  \x9B"].concat(),
        _ => r.value.to_vec(),
    };
    let vw = t.width(&value);
    let vx = (x + w - aside - vw).max(x + nw + s.px(16));
    let changed = if r.changed && !on { s.paint(CYAN, 1000) } else { main };
    t.draw(c, vx, base, &value, changed);
    if let Kind::Checked(held) = r.kind {
        let (side, right) = (s.px(MARK), x + w);
        let mid = y + s.px(34) / 2;
        if held {
            c.rect((right - side, mid - side / 2, side, side), s.paint(CYAN, 1000));
        } else {
            c.rect((right - side, mid - s.px(1), side, s.px(2)), s.paint(AMBER, 1000));
        }
    }
    let y = y + s.px(34) + s.px(4);
    let p = if on { s.paint(INK, 800) } else { s.paint(PAPER, 600) };
    small.lines(under(r, on), w, |n, line| {
        small.draw(c, x, small.baseline(y + n * s.px(28), s.px(28)), line, p);
    });
}

fn ask(c: &mut Canvas<'_>, s: &Sheet, a: &Ask<'_>, (x, top, w): (i32, i32, i32), end: i32) {
    let (body, name) = (s.face(Face::Text, 22, 0), s.face(Face::Entry, 27, 0));
    let lines = body.lines(a.text, w, |n, line| {
        let base = body.baseline(top + n * s.px(33), s.px(33));
        body.draw(c, x, base, line, s.paint(PAPER, 820));
    });
    let (mut y, pitch) = (top + lines * s.px(33) + s.px(24), s.px(60));
    let fits = ((end - y) / pitch).max(0) as usize;
    /* The last line says how many more there are, never drops them unsaid. */
    let show = if a.changes.len() > fits { fits.saturating_sub(1) } else { a.changes.len() };
    for (what, was, next) in &a.changes[..show] {
        c.rect((x, y, w, 1), s.paint(PAPER, 140));
        let base = name.baseline(y, pitch);
        name.draw(c, x, base, what, s.paint(PAPER, 1000));
        let nx = x + w - name.width(next);
        name.draw(c, nx, base, next, s.paint(CYAN, 1000));
        let arrow = [was, &b"  \x10  "[..]].concat();
        name.draw(c, nx - name.width(&arrow), base, &arrow, s.paint(PAPER, 620));
        y += pitch;
    }
    if show < a.changes.len() {
        let n = super::super::widget::dec((a.changes.len() - show) as u64);
        let more = [b"and ", n.as_bytes(), b" more"].concat();
        name.draw(c, x, name.baseline(y, pitch), &more, s.paint(WHITE, 1000));
    }
}
