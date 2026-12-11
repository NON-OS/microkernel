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
use crate::wizard_layout::{column, layout, Layout, REVIEW_VALUE_AT};
use crate::{label_w, measure, release, Face};

fn body(l: &Layout, s: &str) -> u32 {
    measure(s, Face::Body, l.body_px, 0.0)
}

fn caps(s: &str) -> String {
    s.chars().map(|c| c.to_ascii_uppercase()).collect()
}

/// A literal setup shows as keys in mono capitals: letters, none lower case.
fn is_keys(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_alphabetic()) && !s.chars().any(|c| c.is_ascii_lowercase())
}

fn every_canvas(mut check: impl FnMut(&str, &Layout, u32)) {
    for c in canvases() {
        let l = layout(c.width, c.height);
        let (_, col_w) = column(c.width, l.unit);
        check(&format!("{}x{}", c.width, c.height), &l, col_w);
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
    assert!(label_w("ENTER NEXT", 14.0) > measure("ENTER NEXT", Face::Mono, 14.0, 0.0));
}

#[test]
fn every_step_fits_the_panel() {
    every_canvas(|at, l, _| {
        for name in PHASE_NAMES {
            let w = label_w("06", l.caption_px) + l.unit + l.unit / 4 + label_w(name, l.caption_px);
            assert!(l.steps_x + w + l.unit <= l.panel_w, "{at}: step {name} is {w} wide");
        }
        for s in ["FIRST-BOOT SETUP".to_string(), release()] {
            let w = label_w(&s, l.label_px);
            assert!(w + 2 * l.unit <= l.panel_w, "{at}: {s} is {w} wide");
        }
    });
}

#[test]
fn every_line_setup_draws_fits_the_column() {
    let lines = literals("../capsule_setup_wizard/src", true);
    assert!(lines.len() > 150, "the scan found the screens' text");
    every_canvas(|at, l, col_w| {
        for lit in &lines {
            let t = &lit.text;
            let w = if is_keys(t) { label_w(t, l.caption_px) } else { body(l, t) };
            assert!(w <= col_w, "{at}: {} \"{t}\" is {w} wide, the column {col_w}", lit.file);
            // Anything short enough to be a list item or a title fits a row
            // and the title size.
            if t.chars().count() <= 40 && !is_keys(t) {
                assert!(w + 3 * l.unit <= l.list_w, "{at}: \"{t}\" overflows a row");
                let title = measure(t, Face::Headline, l.title_px, 0.0);
                assert!(title <= col_w, "{at}: \"{t}\" as a title is {title} wide");
            }
        }
    });
}

#[test]
fn text_put_together_at_run_time_fits_too() {
    let wifi_driver = literals("../nonos_wifi_client/src/driver", false);
    let wifi_saved = literals("../nonos_wifi_client/src/saved", false);
    every_canvas(|at, l, col_w| {
        let fits = |s: &str, room: u32| {
            let w = body(l, s);
            assert!(w <= room, "{at}: \"{s}\" is {w} wide, has {room}");
        };
        let stars: String = core::iter::repeat_n('*', 64).collect();
        fits(&format!("Passphrase: {stars}"), col_w);
        for lit in &wifi_driver {
            fits(&format!("Wi-Fi card: rtl8821ce: {}", lit.text), col_w);
        }
        for lit in &wifi_saved {
            fits(&format!("Cannot remember it: {}", lit.text), col_w);
        }
        let marker = label_w("PHASE 06 OF 06", l.caption_px) + l.caption_px as u32;
        assert!(marker <= col_w, "{at}: the step marker");
        let scrolled = caps("rows 10 to 18 of 18, Up and Down scroll");
        assert!(label_w(&scrolled, l.caption_px) <= l.list_w, "{at}: the Qwen window line");
        // A 32 character network name in a row, and a 63 character computer
        // name beside its heading on the review.
        fits("Riverside-Library-Guest-Network5", l.list_w - 3 * l.unit);
        let host = "workstation-lab-02-second-floor-east-wing-near-the-print-room-x";
        assert_eq!(host.len(), 63);
        fits(host, col_w - REVIEW_VALUE_AT * l.unit);
    });
}
