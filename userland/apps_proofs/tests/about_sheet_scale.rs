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

//! Each section of lines reports the height it draws, at every scale and text
//! size: scrolled to its end, its last line stands whole above the foot of the
//! pane and nothing is drawn under it. Its own binary, so setting the scale
//! races no other test.

use apps_proofs::about::section::Section;
use apps_proofs::about::sheet::open;
use apps_proofs::about::state::State;
use apps_proofs::about::ui::metrics::{WIN_H, WIN_W};
use apps_proofs::about::ui::proofs::sizes::{pane, Sizes};
use apps_proofs::about::ui::sheet;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::font::ttf::text_scale;

fn ends_whole(section: Section, what: &str) {
    let mut state = State::new();
    state.select(section);
    let lines = open(&state).expect("a section of lines");
    let (w, h) = (scale().px(WIN_W), scale().px(WIN_H));
    let sizes = Sizes::of(w, h);
    let pane = pane(w, h, &sizes);
    let tall = sheet::height(&lines, &pane, &sizes);
    let scroll = tall.saturating_sub(pane.h);
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    sheet::paint(&mut fb, &lines, &pane, scroll, &sizes);
    let last = px.chunks(w as usize).rposition(|r| r.iter().any(|&p| p != 0)).expect("drawn");
    let end = (tall - scroll) as usize;
    assert!(last < end && end <= last + 2 * sizes.row_h as usize, "{what}: {last} of {end}");
}

#[test]
fn every_section_ends_where_it_says_at_every_scale_and_text_size() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            for section in [Section::System, Section::Window, Section::Licenses] {
                ends_whole(section, &format!("q={q} text {steps} {}", section.index()));
            }
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
