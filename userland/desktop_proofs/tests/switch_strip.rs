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
//! A line too long for its width is cut with an ellipsis on a character
//! Where the switcher's strip sits: centred, on screen, its cells inside it
//! side by side, as many as the width holds, and the run's window always in
//! the row (capsule_desktop_shell render/switch/geometry.rs).

use desktop_proofs::switch_geometry::{cell, cell_w, first, fits, panel};
use nonos_toolkit::theme::derive::opaque;

#[test]
fn switch_strip_holds_what_the_width_allows() {
    assert_eq!(fits(1920, 3, cell_w(0)), 3);
    assert_eq!(fits(1920, 40, cell_w(0)), 15);
    assert_eq!(fits(1280, 40, cell_w(0)), 10);
    assert_eq!(fits(100, 40, cell_w(0)), 1, "one at least, cut to the screen");
}

#[test]
fn switch_strip_keeps_the_run_in_the_row() {
    for n in 1..30 {
        let shown = fits(1280, n, cell_w(0));
        for at in 0..n {
            let f = first(at, shown);
            assert!(f <= at && at < f + shown && f + shown <= n, "n {n} at {at}");
        }
    }
    assert_eq!(first(0, 10), 0, "from the start while it fits");
}

#[test]
fn switch_strip_is_centred_and_on_screen() {
    for (w, h) in [(1920, 1080), (1280, 800), (800, 600)] {
        let shown = fits(w, 40, cell_w(0));
        let p = panel(w, h, shown, 1, cell_w(0));
        assert!(p.x + p.w <= w && p.y + p.h <= h, "{w}x{h}");
        assert!((p.x * 2 + p.w).abs_diff(w) <= 1, "{w}x{h} centred");
        assert!(p.y >= 48 && p.y < h / 2, "{w}x{h} above the middle, under the bar");
        let mut right = p.x;
        for i in 0..shown {
            let c = cell(p, i, cell_w(0));
            assert!(c.x >= right && c.y >= p.y, "{w}x{h} cell {i} after the last");
            assert!(c.x + c.w <= p.x + p.w && c.y + c.h <= p.y + p.h);
            right = c.x + c.w;
        }
    }
}

const PAINT: &str = include_str!("../../capsule_desktop_shell/src/render/switch/paint.rs");

/// The strip is drawn over windows, so nothing of theirs may read through
/// its tiles: booted with the 90% panel, a window's text showed between them.
#[test]
fn switch_strip_panel_is_opaque() {
    let call =
        PAINT.lines().find(|l| l.contains("shadow_panel(ctx, p,")).expect("the strip's panel");
    assert!(call.contains("opaque(k.panel)"), "the strip draws on an opaque panel: {call}");
    for panel in [0x0000_0000, 0xE61C_1C22, 0x80FF_FFFF, 0xFF20_2024] {
        assert_eq!(opaque(panel) >> 24, 0xFF, "{panel:#010x}");
        assert_eq!(
            opaque(panel) & 0x00FF_FFFF,
            panel & 0x00FF_FFFF,
            "{panel:#010x} keeps its colour"
        );
    }
}
