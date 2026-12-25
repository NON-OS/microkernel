// NONOS Operating System (AGPL-3.0-or-later)
//! At 1x, 1.25x, 1.5x and 2x a click lands on what was drawn under it: each
//! sidebar entry's painted box, in a window of the manifest's height and in
//! one too short for the entries' full height, and each search result's row,
//! below a head of one band and of two, both read from the metrics at the
//! scale. A window just tall enough for the
//! entries' full height squeezes none, and however short a window, no entry is
//! shorter than its label's line. Its own binary, so setting the scale races no
//! other test.

use capsule_settings_proofs::settings::manifest::HEIGHT;
use capsule_settings_proofs::settings::section::SECTIONS;
use capsule_settings_proofs::settings::ui::metrics::metrics;
use capsule_settings_proofs::settings::ui::nav_geom::{at, pitch, row_w, row_x, row_y};
use capsule_settings_proofs::settings::ui::results_geom::{index_at, row_y as result_y};
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::font::ttf::line_height;

#[test]
fn a_nav_or_result_click_lands_on_what_was_drawn_at_every_scale() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let (m, tall) = (metrics(), scale().px(HEIGHT));
        for win_h in [tall, tall * 3 / 4] {
            let (h, gap) = pitch(win_h);
            assert!(win_h == tall || h < m.nav_h, "q={q}: the short window squeezes nothing");
            for (i, s) in SECTIONS.iter().enumerate() {
                let (x, y, w) = (row_x() as i32, row_y(i, win_h) as i32, row_w() as i32);
                let h = h as i32;
                for (px, py) in [(x, y), (x + w - 1, y + h - 1)] {
                    let what = format!("q={q} {win_h} tall: nav entry {i}");
                    assert!(at(px, py, win_h) == Some(*s), "{what} misses its box");
                }
                assert!(at(x, y + h, win_h).is_none() || gap == 0, "q={q}: the gap clicks");
            }
        }
        let n = SECTIONS.len() as u32;
        let exact = m.nav_top + n * (m.nav_h + m.nav_gap) - m.nav_gap;
        assert_eq!(pitch(exact), (m.nav_h, m.nav_gap), "q={q}: a window that holds them all");
        assert!(pitch(exact - 1).0 < m.nav_h, "q={q}: one pixel short squeezes");
        let line = line_height(m.body_px) as u32;
        assert_eq!(pitch(1).0, line, "q={q}: an entry shorter than its line");
        for i in 0..12 {
            for head in [m.head_h, m.head_h * 2] {
                let y = result_y(i, head);
                let (top, bottom) = (y as i32, (y + m.row_h) as i32);
                let what = format!("q={q}, a head {head} tall: result {i}");
                assert_eq!(index_at(top, 0, 12, head), Some(i), "{what}'s top");
                assert_eq!(index_at(bottom - 1, 0, 12, head), Some(i), "{what}'s bottom");
                assert_ne!(index_at(bottom, 0, 12, head), Some(i), "{what} overruns");
            }
        }
    }
    set_scale(4);
}
