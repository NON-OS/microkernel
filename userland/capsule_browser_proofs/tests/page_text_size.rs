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

//! A page follows the system's text size as a zoom: at the usual size it is
//! drawn at the display's scale, at 200% at twice that, and it reflows to
//! the CSS width that leaves, so its text grows and none of it runs past the
//! window. Its own binary, so setting the scale and text size races no other
//! test.

use capsule_browser_proofs::browser::layout::boxmodel::{css_px, device_px, doc_to_device, page_q};
use capsule_browser_proofs::render::{render_at, text_of};
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::font::ttf::text_scale;

const PAGE: &str = "<p>A paragraph long enough to wrap in a narrow window, so that \
    growing its text has to move words onto new lines rather than off the edge.</p>\
    <p><span style='white-space:nowrap'>short</span></p>";

fn the_usual_text_size_leaves_the_page_at_the_display_scale() {
    text_scale::set_steps(1);
    for q in [4, 5, 6, 8] {
        set_scale(q);
        assert_eq!(page_q(), scale().quarters());
        assert_eq!(device_px(100), scale().px(100) as i32);
    }
    set_scale(4);
}

fn at_200_percent_the_page_is_zoomed_twice_and_reflowed_to_fit() {
    for q in [4, 8] {
        set_scale(q);
        text_scale::set_steps(1);
        let tall = |doc: &capsule_browser_proofs::browser::layout::boxmodel::BoxDocument| {
            doc.frags.iter().filter(|f| text_of(f).is_some()).map(|f| f.h).max().unwrap_or(0)
        };
        let window = scale().px(600) as i32;
        let mut usual = render_at(PAGE, (css_px(window) as u32, 800));
        doc_to_device(&mut usual, page_q());
        text_scale::set_steps(text_scale::step_count() - 1);
        assert_eq!(page_q(), 2 * scale().quarters(), "q={q}");
        assert_eq!(device_px(100), 2 * scale().px(100) as i32, "q={q}");
        let mut big = render_at(PAGE, (css_px(window) as u32, 800));
        doc_to_device(&mut big, page_q());
        assert!(tall(&big) >= 2 * tall(&usual) - 2, "q={q}: {} for {}", tall(&big), tall(&usual));
        for f in big.frags.iter().filter(|f| text_of(f).is_some()) {
            assert!(
                f.x + f.w <= window,
                "q={q}: {:?} ends at {} in {window}",
                text_of(f),
                f.x + f.w
            );
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}

/* One test, as the two set the same scale and text size. */
#[test]
fn a_page_zooms_with_the_text_size() {
    the_usual_text_size_leaves_the_page_at_the_display_scale();
    at_200_percent_the_page_is_zoomed_twice_and_reflowed_to_fit();
}
