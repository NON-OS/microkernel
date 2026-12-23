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

//! The scale the window manager and the apps take their sizes by: derived
//! from the canvas alone, so a panel shows the desktop at the size a panel
//! of its canvas's size would.

use crate::displays::{canvases, DISPLAYS};
use scale_rule::quarters_for;

#[path = "../../capsule_install/brand/src/scale_rule.rs"]
mod scale_rule;

/// Screen pixels per logical pixel on a canvas: the compositor's doubling
/// times the scale of the canvas, in quarters.
fn on_screen(c: &crate::displays::Canvas) -> u32 {
    c.compositor * quarters_for(c.width, c.height)
}

#[test]
fn a_display_shows_the_desktop_as_its_canvas_size_asks() {
    // (display, quarters on screen through the half-size canvas, and through
    // the full-size canvas the compositor falls back to)
    let want = [
        ((1024, 768), 4, 4),
        ((1280, 720), 4, 4),
        ((1366, 768), 4, 4),
        ((1440, 900), 4, 4),
        ((1920, 1080), 5, 5),
        ((2560, 1440), 8, 6),
        ((3440, 1440), 8, 6),
        ((2560, 1600), 8, 6),
        ((3840, 2160), 10, 8),
    ];
    let all = canvases();
    for (display, halved, full) in want {
        let mine: Vec<_> = all.iter().filter(|c| c.display == display).collect();
        assert_eq!(on_screen(mine[0]), halved, "{display:?} through the compositor's canvas");
        let fallback = mine.get(1).map_or(halved, |c| on_screen(c));
        assert_eq!(fallback, full, "{display:?} on a full-size canvas");
    }
    for c in &all {
        let q = on_screen(c);
        assert!((4..=10).contains(&q), "{c:?}: {q} quarters is under 1x or over 2.5x");
    }
    assert_eq!(DISPLAYS.len(), want.len());
}

#[test]
fn a_half_size_canvas_is_drawn_as_a_panel_of_its_size_is() {
    for c in canvases().iter().filter(|c| c.compositor == 2) {
        let panel = canvases()
            .into_iter()
            .find(|p| p.compositor == 1 && (p.width, p.height) == (c.width, c.height));
        let alone = quarters_for(c.width, c.height);
        if let Some(p) = panel {
            assert_eq!(alone, quarters_for(p.width, p.height), "{c:?}");
        }
        assert!(alone <= 5, "{c:?}: a halved canvas is never drawn past 1.25");
    }
}

#[test]
fn the_scale_grows_with_the_short_side_only() {
    assert_eq!(quarters_for(3440, 1439), 5, "an ultrawide below 1440 high");
    assert_eq!(quarters_for(1440, 900), 4, "a panel under 1000 high");
    assert_eq!(quarters_for(3440, 1440), 6);
    assert_eq!(quarters_for(1440, 2560), 6, "portrait reads its short side");
    assert_eq!(quarters_for(5120, 2880), 8);
    let mut last = 0;
    for short in (600..3000).step_by(20) {
        let q = quarters_for(short * 2, short);
        assert!(q >= last, "never shrinks as the canvas grows");
        last = q;
    }
}
