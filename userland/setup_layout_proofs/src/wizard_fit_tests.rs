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

//! Every line first-boot setup draws fits the box it is drawn in, on every
//! canvas, measured in the real faces of the brand at the sizes of the layout.

use crate::displays::canvases;
use crate::literals::literals;
use crate::server::order::PHASE_NAMES;
use crate::wizard_layout::{layout, Layout};
use crate::{measure, Face};

fn every_canvas(mut check: impl FnMut(&str, &Layout)) {
    for c in canvases() {
        check(&format!("{}x{}", c.width, c.height), &layout(c.width, c.height));
    }
}

/// A face that failed to parse would measure every string as nothing and
/// pass every fit below; these are the real faces, measuring real widths.
#[test]
fn the_brand_faces_load_and_measure() {
    for face in [Face::Body, Face::Headline, Face::Mono] {
        let short = measure("NONOS", face, 17.0, 0.0);
        let long = measure("NONOS installs onto a disk", face, 17.0, 0.0);
        assert!(short > 30 && long > 3 * short, "{short} {long}");
        assert!(crate::line_h(face, 17.0) >= 17);
    }
    assert!(measure("NONOS", Face::Body, 34.0, 0.0) > measure("NONOS", Face::Body, 17.0, 0.0));
}

#[test]
fn every_phase_fits_beside_the_column() {
    every_canvas(|at, l| {
        for name in PHASE_NAMES {
            let w = measure(name, Face::Headline, l.rail_px, 0.0);
            assert!(l.edge + w + l.px(8) <= l.col_x - l.reach, "{at}: {name} is {w} wide");
        }
    });
}

/// Lines break between words, so a line fits when each of its words does.
/// The narrowest text is set in is the answers of the review.
#[test]
fn every_word_setup_draws_fits_its_line() {
    let lines = literals("../capsule_setup_wizard/src", true);
    assert!(lines.len() > 120, "the scan found the screens' text");
    every_canvas(|at, l| {
        for lit in &lines {
            for word in lit.text.split(' ') {
                let w = measure(word, Face::Headline, l.body_px, 0.0);
                assert!(w <= l.col_w - l.px(290), "{at}: {} \"{word}\"", lit.file);
            }
        }
    });
}

#[test]
fn text_put_together_at_run_time_takes_two_lines_at_most() {
    let wifi_driver = literals("../nonos_wifi_client/src/driver", false);
    let wifi_saved = literals("../nonos_wifi_client/src/saved", false);
    assert!(!wifi_driver.is_empty() && !wifi_saved.is_empty());
    every_canvas(|at, l| {
        let fits = |s: &str, px: f32| {
            let w = measure(s, Face::Body, px, 0.0);
            // A fifth of a line may be left over where one breaks.
            assert!(w * 10 <= 18 * l.col_w, "{at}: \"{s}\" is {w} wide");
        };
        for lit in &wifi_driver {
            fits(&format!("Wi-Fi card: rtl8821ce: {}", lit.text), l.hint_px);
        }
        for lit in &wifi_saved {
            fits(&format!("Cannot remember it: {}", lit.text), l.body_px);
        }
    });
}
