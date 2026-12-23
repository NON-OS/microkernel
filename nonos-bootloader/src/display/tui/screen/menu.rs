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

//! The boot menu on the monolith: every entry by name, the selected one large
//! with its sentence, and what this machine lacks for it in amber.

use alloc::vec::Vec;

use super::super::canvas::Canvas;
use super::super::face::Face;
use super::super::fill::polygon;
use super::super::model::{Entry, EntryKind, Menu};
use super::super::scene::{Cover, Shade};
use super::super::widget::dec;
use super::{Key, Sheet, AMBER, CYAN, PAPER, WHITE};

pub const SHADES: [Shade; 2] =
    [Shade::Left(&[(0, 950), (499, 880), (768, 450), (1037, 0)]), Shade::Foot(216, 800)];

/// Where the lit mark of the scene begins, in the pixels of the art.
const MARK_X: f32 = 1200.0;

/// The monolith stands at the right, so a narrow display crops the left.
pub fn cover(s: &Sheet) -> Cover {
    Cover::new(s.w, s.h, 1000)
}

/// What this machine lacks for an entry it would be refused under.
fn lacks(e: &Entry<'_>) -> Vec<u8> {
    let mut out = Vec::new();
    for name in e.missing() {
        out.extend_from_slice(if out.is_empty() { b"Refused here, missing: " } else { b", " });
        out.extend_from_slice(name);
    }
    out
}

/// A setting, which stands apart from the entries that boot.
fn setting(e: &Entry<'_>) -> bool {
    matches!(e.kind, EntryKind::Toggle { .. })
}

/// The menu; `keys` are the ones that work.
pub fn draw(c: &mut Canvas<'_>, s: &Sheet, m: &Menu<'_>, keys: &[Key<'_>]) {
    s.logo(c);
    let x = s.margin();
    let (item, on) = (s.face(Face::Entry, 38, -20), s.face(Face::Select, 60, -30));
    let body = s.face(Face::Text, 22, 0);
    let indent = s.px(46);
    let room = (cover(s).at(MARK_X, 0.0).0 as i32 - s.px(24) - x).min(s.px(640)) - indent;
    let missing = m.selected().map(lacks).unwrap_or_default();
    let about = m.selected().map_or(&b""[..], |e| e.about);
    let said = body.lines(about, room, |_, _| {}) + body.lines(&missing, room, |_, _| {});

    /* The entries keep their pitch where there is room, and close up to
     * stay between the logo and the keys where there is not. */
    let gaps = m.entries.iter().filter(|e| setting(e)).count() as i32 * s.px(22);
    let block = s.px(74) + s.px(4) + said * s.px(32) + s.px(26);
    let others = (m.entries.len() as i32 - 1).max(1);
    let (top, end) = (s.logo_foot() + s.px(20), s.foot_top() - s.px(20));
    let pitch = ((end - top - block - gaps) / others).clamp(1, s.px(66));
    let high = block + gaps + others * pitch;
    let mut y = s.px(252).min(end - high).max(top);

    for (i, e) in m.entries.iter().enumerate() {
        y += if setting(e) { s.px(22) } else { 0 };
        let tint = |rgb: u32| if e.danger { AMBER } else { rgb };
        let state: &[u8] = match e.kind {
            EntryKind::Toggle { on: true } => b"on",
            EntryKind::Toggle { on: false } => b"off",
            _ => b"",
        };
        if i != m.sel {
            let dim = if e.danger { 1000 } else { 660 };
            let base = item.baseline(y, pitch);
            let w = item.draw(c, x, base, e.label, s.paint(tint(PAPER), dim));
            item.draw(c, x + w + s.px(18), base, state, s.paint(tint(PAPER), dim));
            y += pitch;
            continue;
        }
        slash(c, s, x, y);
        let base = on.baseline(y, s.px(74));
        let w = on.draw(c, x + indent, base, e.label, s.paint(tint(WHITE), 1000));
        on.draw(c, x + indent + w + s.px(24), base, state, s.paint(tint(PAPER), 800));
        y += s.px(74) + s.px(4);
        for (text, p) in [(about, s.paint(PAPER, 800)), (&missing[..], s.paint(AMBER, 1000))] {
            y += s.px(32)
                * body.lines(text, room, |n, line| {
                    let base = body.baseline(y + n * s.px(32), s.px(32));
                    body.draw(c, x + indent, base, line, p);
                });
        }
        y += s.px(26);
    }
    match m.default_entry().filter(|_| m.remaining_s > 0) {
        Some(e) => {
            let left = [dec(m.remaining_s as u64).as_bytes(), b" s"].concat();
            s.foot(c, keys, &[e.label, b" starts in "].concat(), &left);
        }
        None => s.foot(c, keys, b"", b""),
    }
}

/// The stroke of the mark beside the selected entry, whose line starts at `y`.
fn slash(c: &mut Canvas<'_>, s: &Sheet, x: i32, y: i32) {
    let u = s.px(300) as f32 / 300.0;
    let at = |px: f32, py: f32| (x as f32 + px * u, y as f32 + (17.0 + py) * u);
    /* From (3, 38) to (23, 2), 4 wide: half the width along its normal. */
    let (nx, ny) = (1.748, 0.971);
    let points = [
        at(3.0 - nx, 38.0 - ny),
        at(23.0 - nx, 2.0 - ny),
        at(23.0 + nx, 2.0 + ny),
        at(3.0 + nx, 38.0 + ny),
    ];
    polygon(c, &points, s.paint(CYAN, 1000));
}
