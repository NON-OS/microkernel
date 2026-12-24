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

//! A web page is drawn in a letterbox: the page area cut to whole steps of
//! 200 by 100 CSS px, centred across, at the top. The size a page reads is
//! that box's, in those steps, whatever the window, sidebar and scale.

use capsule_browser_proofs::browser::layout::boxmodel::to_css;
use capsule_browser_proofs::browser::ui::layout::{compute, SidebarMode};
use capsule_browser_proofs::browser::ui::letterbox::{letterbox, step, STEP_H, STEP_W};
use capsule_browser_proofs::browser::ui::rect::Rect;

#[test]
fn a_size_goes_down_to_whole_steps_and_under_one_step_stays() {
    assert_eq!((STEP_W, STEP_H), (200, 100));
    assert_eq!(step(1301, STEP_W), 1200);
    assert_eq!(step(1200, STEP_W), 1200);
    assert_eq!(step(703, STEP_H), 700);
    assert_eq!(step(199, STEP_W), 199, "a page area under one step is given as it is");
    assert_eq!(step(0, STEP_H), 0);
}

#[test]
fn the_box_is_centred_across_and_set_at_the_top() {
    let area = Rect::new(300, 48, 1301, 703);
    assert_eq!(letterbox(area, 4), Rect::new(350, 48, 1200, 700));
    // At 1.25x the page area is 1040 by 562 CSS px: 1000 by 500 of them.
    let b = letterbox(area, 5);
    assert_eq!((b.w, b.h), (1250, 625));
    assert_eq!((to_css(b.w, 5), to_css(b.h, 5)), (1000, 500));
    assert_eq!((b.x, b.y), (300 + (1301 - 1250) / 2, 48));
}

/* At every scale and size the box fits the area and reads, in CSS px, the
 * stepped size of the whole area: no pixel of the window shows through. */
#[test]
fn every_size_at_every_scale_reads_in_whole_steps() {
    for q in 3..=16u32 {
        for dev in (0..2600).step_by(7) {
            let area = Rect::new(10, 20, dev, dev / 2 + 3);
            let b = letterbox(area, q);
            assert!(b.w <= area.w && b.h <= area.h && b.w >= 0 && b.h >= 0, "q={q} {area:?} {b:?}");
            assert!(b.x >= area.x && b.x + b.w <= area.x + area.w, "q={q} {area:?} {b:?}");
            let read = |d: i32, by: u32| step(to_css(d, q).max(0) as u32, by);
            assert_eq!(read(b.w, STEP_W), read(area.w, STEP_W), "q={q} width {area:?}");
            assert_eq!(read(b.h, STEP_H), read(area.h, STEP_H), "q={q} height {area:?}");
            let css_w = to_css(b.w, q).max(0) as u32;
            assert!(css_w < STEP_W || css_w % STEP_W < 2, "q={q}: {css_w} css px wide");
        }
    }
}

#[test]
fn the_whole_page_area_is_the_frame_and_own_pages_fill_it() {
    let lay = compute(1600, 900, SidebarMode::Rail);
    assert_eq!(lay.content, lay.frame, "until a web page is drawn, the view takes it all");
    let paint = include_str!("../../capsule_browser/src/browser/app/paint.rs");
    let at = paint.find("state.on_own = shell.own_page").expect("own page decided");
    let rest = &paint[at..];
    let boxed = rest.find("if !state.on_own {\n        state.layout.content = letterbox(state.layout.frame, page_q());");
    let sized = rest.find("let size = (state.layout.content.w");
    assert!(boxed.is_some() && boxed < sized, "the letterbox is set before the page is sized");
    let view = include_str!("../../capsule_browser/src/browser/state/css_view.rs");
    assert!(
        view.contains("(step(css(self.viewport_w), STEP_W), step(css(self.viewport_h), STEP_H))")
    );
    let draw = include_str!("../../capsule_browser/src/browser/paint/paint.rs");
    assert!(draw.contains("if lay.frame != lay.content {"), "the margins are painted");
}
