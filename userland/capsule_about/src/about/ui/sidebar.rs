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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text::{centre_top, left, mono_left};

use crate::about::data::build::VERSION;
use crate::about::data::product::NAME;
use crate::about::format::trimmed;
use crate::about::section::SECTIONS;
use crate::about::state::State;

use super::hit::Target;
use super::metrics::{frame, Frame};
use super::mono::valid;
use super::nav_geom::rect;

/// The rail: the sections as plain words on the ground of the window, the
/// open one in the accent and the one under the pointer in white.
pub fn paint(fb: &mut PaintBuffer, state: &State) {
    let (r, f) = (roles(), frame(state.fb_w, state.fb_h));
    for (i, section) in SECTIONS.iter().enumerate() {
        let ink = if *section == state.section {
            r.accent
        } else if state.hover == Some(Target::Nav(*section)) {
            r.text
        } else {
            r.text_2
        };
        let top = centre_top(rect(&f, i).y, f.nav_h, f.nav_px);
        left(fb, f.nav_x, top, valid(section.nav_label()), ink, f.nav_px);
    }
    paint_foot(fb, &f, state.fb_h);
}

// Which system this is and which image of it, from the VERSION file the
// build embeds.
fn paint_foot(fb: &mut PaintBuffer, f: &Frame, h: u32) {
    let r = roles();
    let y = h.saturating_sub(f.foot_h + f.name_up) as i32;
    left(fb, f.nav_x, y, valid(NAME), r.text_2, f.foot_px);
    let version = valid(trimmed(VERSION));
    mono_left(fb, f.nav_x, y + f.name_step as i32, version, r.muted, f.foot_px);
}
