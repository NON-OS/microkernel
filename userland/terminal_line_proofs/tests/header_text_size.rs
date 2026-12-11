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

//! The header band of the terminal at every text size up to 200%, on every
//! display scale: at the usual size it is its 1x height, and at each step it
//! holds the line its row draws. Its own binary, so setting the scale and the
//! text size races no other test.

use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::{line_height, text_scale};
use terminal_line_proofs::header::header_h;

#[test]
fn the_header_holds_its_line_at_every_text_size() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let s = scale();
        text_scale::set_steps(1);
        assert_eq!(header_h(), s.px(28), "q={q}: the usual text size moved the header");
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let line = line_height(s.font(TextRole::Body.px())).max(0) as u32;
            assert!(line < header_h(), "q={q} text size {steps}: {} for {line}", header_h());
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
