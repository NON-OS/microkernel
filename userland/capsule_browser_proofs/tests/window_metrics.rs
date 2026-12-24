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

//! The window's measures a script reads: the viewport's width and height
//! in CSS px, and the display scale in quarters, which the prelude turns
//! into `devicePixelRatio`: always 4, a ratio of 1, whatever the display
//! and text scale. Anything else asked is 0.

use capsule_browser_proofs::browser::dom::Dom;
use nonos_toolkit::design::scale::set_scale;

fn page() -> Dom {
    let mut d = Dom::new();
    d.viewport = (683, 384);
    d
}

#[test]
fn width_and_height_are_the_viewport() {
    let d = page();
    assert_eq!(d.window_metric(0), 683);
    assert_eq!(d.window_metric(1), 384);
}

#[test]
fn every_display_scale_reads_as_a_ratio_of_one() {
    let d = page();
    for q in [4, 5, 6, 8, 16] {
        set_scale(q);
        assert_eq!(d.window_metric(2), 4, "at {q} quarters");
    }
    set_scale(4);
}

#[test]
fn the_bridge_tells_the_page_the_fixed_ratio() {
    let bridge = include_str!("../../capsule_browser/src/qjs_bridge/media.rs");
    assert!(bridge.contains("dom(host).window_metric(which)"));
    assert!(!bridge.contains("page_q"), "the real scale reaches no script");
}

#[test]
fn an_unknown_measure_is_zero() {
    let d = page();
    for which in [-1, 3, 99, i32::MAX] {
        assert_eq!(d.window_metric(which), 0);
    }
}
