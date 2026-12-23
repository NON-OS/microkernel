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

//! About at every text size up to 200%, on every display scale: an entry of
//! the rail, the foot, a line of a list and a line of a sentence each hold
//! their text, and the rail stays above the name at its foot. Its own binary,
//! so setting the scale and the text size races no other test.

use apps_proofs::about::section::SECTIONS;
use apps_proofs::about::ui::metrics::{frame, WIN_H, WIN_W};
use apps_proofs::about::ui::nav_geom::rect;
use apps_proofs::about::ui::proofs::sizes::Sizes;
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::font::ttf::{line_height, text_scale};

fn line(px: f32) -> u32 {
    line_height(px).max(0) as u32
}

#[test]
fn every_text_size_stays_inside_its_band() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let (w, h) = (scale().px(WIN_W), scale().px(WIN_H));
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (f, s, what) = (frame(w, h), Sizes::of(w, h), format!("q={q} text size {steps}"));
            let bands = [
                (f.nav_px, f.nav_h),
                (f.foot_px, f.foot_h),
                (f.foot_px, f.name_step),
                (s.label, s.row_h),
                (s.lead, s.lead_h),
                (s.value, s.value_h),
            ];
            for (k, (px, band)) in bands.into_iter().enumerate() {
                assert!(line(px) <= band, "{what}: band {k} is {band} for {} px", line(px));
            }
            let last = rect(&f, SECTIONS.len() - 1);
            assert!(last.y + last.h <= h - f.foot_h, "{what}: the rail leaves the window");
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
