// NONOS Operating System (AGPL-3.0-or-later)
//! The shell at every text size up to 200%, on every display scale: the menu
//! bar, tab strip, status bar and an explorer row each hold a line of chrome
//! text, and at every zoom a code line is never shorter than the body text
//! drawn in it; at the usual text size every one is its 1x size.

use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::font::ttf::{line_height as drawn, text_scale};

use super::square_tests::lock;
use crate::layout::{
    body_px, chrome_px, footer_h, line_height, row_h, tabbar_h, titlebar_h, MAX_SCALE, MIN_SCALE,
};

fn line(px: f32) -> u32 {
    drawn(px).max(0) as u32
}

#[test]
fn every_text_size_stays_inside_its_band_and_line() {
    let _g = lock();
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let s = scale();
        text_scale::set_steps(1);
        let usual = (titlebar_h(), tabbar_h(), footer_h(), row_h(), line_height(2));
        assert_eq!(usual, (s.px(26), s.px(32), s.px(26), s.px(24), s.px(22)), "q={q}");
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (chrome, what) = (line(chrome_px()), format!("q={q} text size {steps}"));
            for (name, band) in [
                ("menu", titlebar_h()),
                ("tabs", tabbar_h()),
                ("status", footer_h()),
                ("row", row_h()),
            ] {
                assert!(chrome <= band, "{what}: the {name} band holds {band} for {chrome}");
            }
            for z in MIN_SCALE..=MAX_SCALE {
                assert!(line(body_px(z)) <= line_height(z), "{what}: zoom {z} overlaps its lines");
            }
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
