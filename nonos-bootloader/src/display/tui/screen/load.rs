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

//! The loading screen and a refusal, on the monolith seen straight on. The
//! mark on the slab lights by the share of the checks that have passed: its
//! ring clockwise from the top, its slash along its length from the foot. The
//! ledger stands under it: a line for each check the loader reached, what it
//! found, its measured time, and a square that fills once it has passed. As
//! the kernel takes over the mark is whole, and the line at the foot counts in
//! amber what was not checked. A refusal stops the light where the checks
//! stopped and turns it amber, with the reason and the remedy at the left.

use super::super::canvas::{Canvas, Paint};
use super::super::face::{mark, Face, Type};
use super::super::fill::Point;
use super::super::model::{Check, Outcome, Refusal, State, Verify};
use super::super::scene::{Cover, Shade};
use super::super::widget::dec;
use super::{Key, Sheet, AMBER, CYAN, PAPER};

/// The tile the mark on the slab belongs to: its top left and height in the
/// pixels of the art, and the centre the light turns about.
const TILE: (Point, f32) = ((640.6, 129.7), 710.2);
const CENTRE: Point = (958.0, 485.0);
/// The slash of that mark: the middle of its foot and of its head, and half its
/// width across.
const SLASH: (Point, Point, f32) = ((837.6, 618.5), (1081.35, 351.0), 16.6);
/// The left edge and the foot of that mark, the first line under it, and the
/// top of the lit sill at the foot of the slab, which the lines end above.
const MARK_X: f32 = 825.0;
pub const MARK_FOOT: f32 = 632.0;
const ROWS_Y: f32 = 660.0;
const SILL_Y: f32 = 820.0;
/// The lit posts beside the slab, at their inner edge on the left, and the top
/// of their feet: a ledger as wide as they stand ends above those.
const POST_X: f32 = 668.0;
const POST_Y: f32 = 794.0;
/// The column of the ledger, its lines, and where a value starts.
const COLUMN: i32 = 540;
const PITCH: i32 = 32;
const VALUE: i32 = 134;
/// How much of its brightness a line keeps before its check has passed.
const WAITS: u32 = 62;

pub fn cover(s: &Sheet) -> Cover {
    Cover::new(s.w, s.h, 500)
}

pub fn shades(s: &Sheet) -> [Shade; 3] {
    let (x, y) = cover(s).at(960.0, 744.0);
    let r = |u: i32| s.px(u).max((u as f32 * cover(s).scale) as i32);
    [
        Shade::Pool { at: (x as i32, y as i32), radii: (r(420), r(130)), whole: 450, opacity: 750 },
        Shade::Foot(184, 850),
        Shade::Left(&[(0, 930), (461, 800), (691, 0), (1306, 0), (1728, 880)]),
    ]
}

/// The sine of `turns` of a circle, within a thousandth, for `turns` in 0..=1.
fn sine(turns: f32) -> f32 {
    let (d, sign) = if turns <= 0.5 { (turns * 360.0, 1.0) } else { (turns * 360.0 - 180.0, -1.0) };
    let k = d * (180.0 - d);
    sign * 4.0 * k / (40_500.0 - k)
}

/// How much of the pixel at `p` lies in the first `share` of the circle about
/// `centre`, clockwise from the top.
pub fn lit(p: Point, centre: Point, share: f32) -> f32 {
    if share <= 0.0 || share >= 1.0 {
        return if share <= 0.0 { 0.0 } else { 1.0 };
    }
    let (dx, dy) = (p.0 - centre.0, p.1 - centre.1);
    let (sin, cos) = (sine(share), sine(if share < 0.75 { share + 0.25 } else { share - 0.75 }));
    let (after, before) = (dx + 0.5, 0.5 - dx * cos - dy * sin);
    let v = if share <= 0.5 { after.min(before) } else { after.max(before) };
    v.clamp(0.0, 1.0)
}

/// The slash in display pixels: its foot, its head and half its width.
pub fn slash(s: &Sheet) -> (Point, Point, f32) {
    let (cv, (foot, head, half)) = (cover(s), SLASH);
    (cv.at(foot.0, foot.1), cv.at(head.0, head.1), half * cv.scale)
}

/// How much of the pixel at `p` of the mark is lit at `share`: on the slash by
/// how far along it the pixel lies, whole across its width, so no edge of the
/// turning light shows where the slash crosses the centre; on the ring by the
/// circle about `centre`.
pub fn glow(p: Point, centre: Point, (foot, head, half): (Point, Point, f32), share: f32) -> f32 {
    let (ax, ay) = (head.0 - foot.0, head.1 - foot.1);
    let (dx, dy) = (p.0 - foot.0, p.1 - foot.1);
    let square = (ax * ax + ay * ay).max(1.0);
    /* The length, by Newton from above it: core has no square root here. */
    let mut long = ax.abs() + ay.abs();
    for _ in 0..5 {
        long = (long + square / long.max(1.0)) * 0.5;
    }
    let (along, across) = ((dx * ax + dy * ay) / long, ((dx * ay - dy * ax) / long).abs());
    let on = (half + 0.5 - across).clamp(0.0, 1.0);
    let part =
        if share >= 1.0 { 1.0 } else { (share.max(0.0) * long - along + 0.5).clamp(0.0, 1.0) };
    let part = if share <= 0.0 { 0.0 } else { part };
    on * part + (1.0 - on) * lit(p, centre, share)
}

fn light(c: &mut Canvas<'_>, s: &Sheet, v: &Verify<'_>, rgb: u32) {
    let cv = cover(s);
    let (at, centre) = (cv.at(TILE.0 .0, TILE.0 .1), cv.at(CENTRE.0, CENTRE.1));
    let share = v.lit() as f32 / v.checks.len().max(1) as f32;
    let slash = slash(s);
    mark(c, at, TILE.1 * cv.scale, s.paint(rgb, 1000), |p| glow(p, centre, slash, share));
}

/// The lines the loader has reached: up to the last check that is not still
/// waiting, and the first one before any has begun.
fn reached<'a>(v: &Verify<'a>) -> &'a [Check<'a>] {
    let n = v.checks.iter().rposition(|k| k.state != State::Pending).map_or(1, |i| i + 1);
    &v.checks[..n.min(v.checks.len())]
}

/// The top of a ledger of `n` lines, and how far apart they stand: closer where
/// larger text would reach the mark. It keeps its place as the lines come.
fn ledger_place(s: &Sheet, n: usize) -> (i32, i32) {
    let at = |y: f32| cover(s).at(0.0, y).1 as i32;
    let (n, mark) = (n.max(1) as i32, at(MARK_FOOT) + s.px(6));
    let wide = (s.w - s.px(COLUMN)) / 2 < cover(s).at(POST_X, 0.0).0 as i32;
    let end = at(if wide { POST_Y } else { SILL_Y }).min(s.foot_top() - s.px(12));
    let pitch = s.px(PITCH).min((end - mark) / n);
    (at(ROWS_Y).min(end - n * pitch), pitch)
}

/// The ledger, its column starting at `x`.
fn ledger(c: &mut Canvas<'_>, s: &Sheet, v: &Verify<'_>, x: i32) {
    let rows = reached(v);
    let (mut y, pitch) = ledger_place(s, v.checks.len());
    /* Smaller where the lines stand so close that they would touch. */
    let size = (s.units_of(pitch) * 25 / 32).min(20);
    let (label, value) = (s.face(Face::Strong, size, 0), s.face(Face::Mono, size - 1, 0));
    for k in rows {
        let waits = matches!(k.state, State::Pending | State::Running);
        let ink = |thousandths: u32| {
            s.paint(PAPER, if waits { thousandths * WAITS / 100 } else { thousandths })
        };
        let (side, right) = (s.px(14), x + s.px(COLUMN));
        let square = (right - side, y + (pitch - side) / 2, side, side);
        match k.state {
            State::Passed => c.rect(square, s.paint(CYAN, 1000)),
            State::Refused => c.rect(square, s.paint(AMBER, 1000)),
            State::Unchecked => {
                let t = s.px(2);
                c.rect((square.0, square.1 + (side - t) / 2, side, t), s.paint(AMBER, 1000));
            }
            State::Pending | State::Running => {
                c.frame(square, s.px(2), s.paint(PAPER, 450 * WAITS / 100));
            }
        }
        let time = match (k.state, k.ms) {
            (State::Unchecked, _) => b"not checked".to_vec(),
            (_, Some(ms)) => [dec(ms as u64).as_bytes(), b" ms"].concat(),
            _ => b"".to_vec(),
        };
        let mono = value.baseline(y, pitch);
        let end = square.0 - s.px(18) - value.width(&time);
        value.draw(c, end, mono, &time, ink(720));
        let from = x + s.px(VALUE);
        let room = end - s.px(12) - from;
        value.draw(c, from, mono, &short(k.value, |t| value.width(t) <= room), ink(1000));
        label.draw(c, x, label.baseline(y, pitch), &named(k.label), ink(800));
        y += pitch;
    }
}

/// What the screen calls each of the loader's checks, in words, the hash or
/// the value it found beside it: the serial lines keep the loader's names.
pub const NAMED: [(&[u8], &[u8]); 5] = [
    (b"MEASURE", b"Kernel hash"),
    (b"SIGNATURE", b"Signed with"),
    (b"ROLLBACK", b"Version"),
    (b"PROOF", b"Build proof"),
    (b"IMAGE", b"Kernel size"),
];

/// The words for the check the loader names `label`; a name it has none for
/// as a sentence.
pub fn named(label: &[u8]) -> alloc::vec::Vec<u8> {
    match NAMED.iter().find(|(name, _)| *name == label) {
        Some((_, words)) => words.to_vec(),
        None => sentence(label),
    }
}

/// A capital, then small letters: the ledger names its lines in capitals.
fn sentence(s: &[u8]) -> alloc::vec::Vec<u8> {
    let mut out = s.to_ascii_lowercase();
    if let Some(first) = out.first_mut() {
        first.make_ascii_uppercase();
    }
    out
}

/// A hash cut to 16 digits, and anything cut to what `fits`, with an ellipsis
/// where it was cut.
fn short(v: &[u8], fits: impl Fn(&[u8]) -> bool) -> alloc::vec::Vec<u8> {
    let hash = v.len() > 16 && v.iter().all(u8::is_ascii_hexdigit);
    let whole = if hash { 16 } else { v.len() };
    let cut = |n: usize| {
        let mut t = v[..n].to_vec();
        if n < v.len() {
            t.push(b'\x85');
        }
        t
    };
    (0..=whole).rev().map(cut).find(|t| fits(t)).unwrap_or_default()
}

/// The checks as they run. A quiet boot shows the light and no `rows`.
pub fn draw(
    c: &mut Canvas<'_>,
    s: &Sheet,
    v: &Verify<'_>,
    rows: bool,
    keys: &[Key<'_>],
    right: &[u8],
) {
    s.logo(c);
    light(c, s, v, CYAN);
    if rows {
        ledger(c, s, v, (s.w - s.px(COLUMN)) / 2);
    }
    match v.unchecked() {
        n if n > 0 && v.outcome == Outcome::Verified => {
            let said = [right, b", ", dec(n as u64).as_bytes(), b" not checked"].concat();
            s.foot_in(c, keys, &said, b"", s.paint(AMBER, 1000));
        }
        _ => s.foot(c, keys, right, b""),
    }
}

/// The words of a refusal at one size: each text, its type, line and paint.
type Block<'a> = (&'a [u8], Type, i32, Paint);

fn blocks<'a>(s: &Sheet, r: &Refusal<'a>, (title, body): (i32, i32)) -> [Block<'a>; 4] {
    let text = s.face(Face::Text, body, 0);
    [
        (r.title, s.face(Face::Strong, title, -30), title * 108 / 100, s.paint(PAPER, 1000)),
        (r.what, text, body * 3 / 2, s.paint(PAPER, 820)),
        (r.remedy, text, body * 3 / 2, s.paint(PAPER, 1000)),
        (r.reason, s.face(Face::Mono, (body - 3).max(18), 0), body * 3 / 2, s.paint(AMBER, 1000)),
    ]
}

/// Between two texts of a refusal.
const GAP: i32 = 18;

fn high(s: &Sheet, room: i32, blocks: &[Block<'_>]) -> i32 {
    let one = |(text, t, line, _): &Block<'_>| t.lines(text, room, |_, _| {}) * s.px(*line);
    blocks.iter().map(one).sum::<i32>() + (blocks.len() as i32 - 1) * s.px(GAP)
}

/// The sizes of a refusal, title and body, largest first.
const SIZES: [(i32, i32); 5] = [(54, 22), (44, 22), (36, 20), (30, 19), (26, 18)];

/// A refused boot. The checks up to it stay under the mark when it was one of
/// them that refused.
pub fn refused(c: &mut Canvas<'_>, s: &Sheet, r: &Refusal<'_>, keys: &[Key<'_>]) {
    s.logo(c);
    let (x, gap) = (s.margin(), s.px(30));
    let room = (cover(s).at(MARK_X, 0.0).0 as i32 - s.px(24) - x).min(s.px(470));
    let middle = (s.w - s.px(COLUMN)) / 2;
    let foot = s.foot_top() - s.px(12);
    let top = s.px(180).min(s.logo_foot() + s.px(64));
    let largest =
        |end: i32| SIZES.into_iter().find(|&z| top + high(s, room, &blocks(s, r, z)) <= end);
    /* On a narrow display the words stand over the ledger; when they are too
     * long for that, the ledger moves aside instead. */
    let (mut end, mut column) = (foot, middle);
    if let Some(v) = r.checks.as_ref().filter(|_| x + room + gap > middle) {
        end = ledger_place(s, v.checks.len()).0 - s.px(GAP);
        if largest(end).is_none() {
            (end, column) = (foot, (x + room + gap).min(s.w - x - s.px(COLUMN)));
        }
    }
    if let Some(v) = &r.checks {
        light(c, s, v, AMBER);
        ledger(c, s, v, column);
    }
    let mut y = top;
    for (text, t, line, p) in blocks(s, r, largest(end).unwrap_or(SIZES[4])) {
        let n = t.lines(text, room, |n, words| {
            t.draw(c, x, t.baseline(y + n * s.px(line), s.px(line)), words, p);
        });
        y += n * s.px(line) + s.px(GAP);
    }
    let left = r.restart_in_s.map(|n| [dec(n as u64).as_bytes(), b" s"].concat());
    match left {
        Some(left) => s.foot(c, keys, b"Restarts in ", &left),
        None => s.foot(c, keys, b"", b""),
    }
}
