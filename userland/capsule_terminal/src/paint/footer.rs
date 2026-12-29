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

use alloc::vec::Vec;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::SPACE;
use nonos_toolkit::theme::roles;
use nonos_toolkit::ttf::text_scale;
use nonos_toolkit::widgets::{Ink, Label, Rect, Separator};

use crate::paint::chrome_ground::chrome_ground;

#[path = "hint_sets.rs"]
pub mod hint_sets;
use hint_sets::{hints, Hint, Mode};

/// Height the hint bar needs: one line of body text and `SPACE.xs` above and
/// below it.
pub fn footer_h() -> u32 {
    let pad = scale().px(u32::from(SPACE.xs));
    Label::new("").size().1.saturating_add(pad.saturating_mul(2))
}

/// The key and label boxes of each of `set` that fits whole in `at`, from
/// `SPACE.lg` in. A key sits `SPACE.xs` from its label and pairs `SPACE.lg`
/// apart, so the pairs group before they read left to right; a pair that would
/// run under the right edge is left off rather than cut. Both gaps grow with
/// the text size, as the words do, so a key never runs into its label.
pub fn hint_boxes(at: Rect, set: &[Hint]) -> Vec<(Rect, Rect)> {
    let (pad, near) = (grown(SPACE.lg), grown(SPACE.xs));
    let right = at.x.saturating_add(at.w).saturating_sub(pad);
    let mut x = at.x.saturating_add(pad);
    let mut out = Vec::new();
    for (key, label) in set {
        let (kw, lw) = (Label::new(key).size().0, Label::new(label).size().0);
        let end = x.saturating_add(kw).saturating_add(near).saturating_add(lw);
        if end > right {
            break;
        }
        let k = Rect { x, w: kw, ..at };
        out.push((k, Rect { x: end - lw, w: lw, ..at }));
        x = end.saturating_add(pad);
    }
    out
}

/// `space` at the display scale, then at the chosen text size.
fn grown(space: u16) -> u32 {
    let px = u64::from(scale().px(u32::from(space)));
    let grown = px * u64::from(text_scale::scale()) / u64::from(text_scale::ONE);
    u32::try_from(grown).unwrap_or(u32::MAX)
}

/// The bar on the window's chrome under a hairline, naming the keys of
/// `mode`. While the find bar is open its own hint takes the bar, so the keys
/// are left off.
pub fn draw_footer(fb: &mut PaintBuffer, at: Rect, mode: Mode, body: u32) {
    fb.fill_rect(at.x, at.y, at.w, at.h, chrome_ground(body, roles().surface.argb()));
    Separator::new().draw(fb, Rect { h: scale().hair(), ..at });
    if mode == Mode::Find {
        return;
    }
    let set = hints(mode);
    for ((key, label), (k, l)) in set.iter().zip(hint_boxes(at, set)) {
        Label::new(key).ink(Ink::Accent).draw(fb, k);
        Label::new(label).ink(Ink::Muted).draw(fb, l);
    }
}
