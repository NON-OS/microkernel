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

//! The skeleton sets the toolkit's scale when it learns the display, before
//! it opens the window or paints, to the scale it draws the frame at. A test
//! binary of its own, so no other test moves the latch.

use nonos_app_skeleton::runner::boot_steps::{bring_up, Steps};
use nonos_app_skeleton::runner::chrome::{learn_display, quarters, quarters_for, widget_quarters};
use nonos_toolkit::design::scale::{scale, set_scale};

const DISPLAYS: [(u32, u32); 5] =
    [(1280, 720), (1366, 768), (1920, 1080), (2560, 1600), (3840, 2160)];

const BOOT: &str = include_str!("../../app_skeleton/src/runner/boot.rs");
const FIT: &str = include_str!("../../app_skeleton/src/runner/fit_display.rs");
const RULE: &str = include_str!("../../app_skeleton/src/runner/fit_rule.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("{needle} is gone"))
}

#[test]
fn learning_the_display_sets_the_widget_scale_to_the_frames() {
    let mut seen = Vec::new();
    for (w, h) in DISPLAYS {
        assert_eq!(widget_quarters(w, h), quarters_for(w, h), "{w}x{h}");
        set_scale(16);
        learn_display(w, h);
        assert_eq!(scale().quarters(), quarters(), "{w}x{h}");
        seen.push(quarters());
    }
    set_scale(4);
    assert_eq!(seen.first(), Some(&4), "a 1x panel stays one to one");
    assert!(seen.iter().any(|&q| q > 4), "a large panel scales up: {seen:?}");
}

/// The steps of bringing a window up, in the order the skeleton takes them
/// (runner/boot_steps.rs), each logged.
#[derive(Default)]
struct Order(Vec<&'static str>);

impl Steps for Order {
    fn fit(&mut self) {
        self.0.push("fit");
    }
    fn open(&mut self) -> Result<(), &'static str> {
        self.0.push("open");
        Ok(())
    }
    fn theme(&mut self) {
        self.0.push("theme");
    }
    fn first_frame(&mut self) -> bool {
        self.0.push("paint");
        true
    }
    fn shown(&mut self, _primed: bool) {}
    fn raise(&mut self) {}
    fn subscribe(&mut self) -> bool {
        true
    }
    fn settle(&mut self) {}
}

#[test]
fn the_scale_is_set_before_the_window_opens_or_paints() {
    let mut order = Order::default();
    bring_up(&mut order).unwrap();
    let at_step = |s| order.0.iter().position(|x| *x == s).unwrap();
    assert!(at_step("fit") < at_step("open"));
    assert!(at_step("fit") < at_step("paint"));
    assert!(at(BOOT, "fn fit(&mut self)") < at(BOOT, "fit_to_display("), "the fit step fits");
    assert!(at(FIT, "learn_display(") < at(FIT, "fit_manifest(manifest"));
}

#[test]
fn the_content_area_grows_by_the_widget_scale_before_the_frame() {
    let grow = at(FIT, "s.px(manifest.width)");
    assert!(at(FIT, "learn_display(") < at(FIT, "let s = scale();"));
    assert!(at(FIT, "let s = scale();") < grow);
    assert!(at(FIT, "s.px(manifest.height)") < at(FIT, "fit_manifest(manifest"));
    assert!(at(RULE, "chrome_growth_at(") < at(RULE, "WINDOW_FRACTION / 100"));
}
