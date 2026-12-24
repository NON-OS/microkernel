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

//! The window switcher with fifty windows open, at every text size up to
//! the largest, on the screens a person meets (render/switch, state/ctx/
//! switch, server/handlers/switch_key.rs): its strip stays on the screen,
//! every press of a run reaches the next of all fifty and round again, and
//! under the row the name of the window the run is on reads whole with
//! which of the fifty it is, the words a screen reader is given on the held
//! log at each press. Its own binary, so setting the scale and the text size
//! races no other test.

use desktop_proofs::render::measure_aa::measure_aa;
use desktop_proofs::shell_switch::{SwitchOrder, Win};
use desktop_proofs::switch_geometry::{
    caption, caption_lines, cell, cell_h, cell_w, first, fits, panel, panel_w,
};
use desktop_proofs::ui_font::{line_h, px, set_scale, UI_PX};
use nonos_toolkit::font::ttf::text_scale;

const OPEN: usize = 50;

/// Each screen and the scale, in quarters, the shell picks for it.
const SCREENS: [(u32, u32, u32); 4] =
    [(1366, 768, 4), (1920, 1080, 5), (2560, 1440, 6), (3840, 2160, 8)];

/// The dock's longest names, and a capsule-store app's of as many bytes as
/// the store keeps, words and one with no space.
const NAMES: [&str; 4] = [
    "Image Viewer",
    "Marketplace",
    "The capsule store's long named application here",
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW",
];

const KEY: &str = include_str!("../../capsule_desktop_shell/src/server/handlers/switch_key.rs");

fn letters(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn fifty_windows_switch_and_read_whole_at_every_text_size() {
    // Every press reaches the next window of the fifty, and round again.
    let mut o = SwitchOrder::default();
    let wins: Vec<Win> = (0..OPEN as u32).map(|i| (100 + i, 1)).collect();
    for &w in &wins {
        o.focused(w);
    }
    let mut seen = Vec::new();
    for t in 0..OPEN as i64 {
        seen.push(o.step(t, false).expect("a window each press"));
    }
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), OPEN, "every window reached once in a run of fifty");
    // The key says the caption on the held log, as the strip shows it.
    assert!(KEY.contains("[SWITCH] ") && KEY.contains("caption(name(ctx, w), at, windows.len())"));
    for (w, h, q) in SCREENS {
        set_scale(q);
        for steps in 0..8 {
            text_scale::set_steps(steps);
            let say = format!("{w}x{h} scale {q}/4 size {steps}");
            // The dock's names each fit their cell whole; cells grow for them.
            let widest = NAMES[..2].iter().map(|n| measure_aa(n, UI_PX)).max().unwrap();
            let cw = cell_w(widest);
            assert!(cw >= widest + px(12), "{say}: a dock name cut in its cell");
            let shown = fits(w, OPEN, cw);
            for at in [0, 9, 24, OPEN - 1] {
                let from = first(at, shown);
                assert!(from <= at && at < from + shown && from + shown <= OPEN, "{say}");
                for name in NAMES {
                    let words = caption(name, at, OPEN);
                    assert!(words.ends_with(&format!("{} of {OPEN}", at + 1)), "{say}");
                    let lines = caption_lines(&words, panel_w(w, shown, cw));
                    let p = panel(w, h, shown, lines.len(), cw);
                    assert!(p.x + p.w <= w && p.y + p.h <= h, "{say}: off the screen");
                    let room = p.w - 2 * px(16);
                    assert!(lines.iter().all(|l| measure_aa(l, UI_PX) <= room), "{say}: {lines:?}");
                    assert_eq!(letters(&lines.concat()), letters(&words), "{say}: {lines:?}");
                    let foot = p.y + px(16) + cell_h() + px(8) + lines.len() as u32 * line_h(UI_PX);
                    assert!(foot <= p.y + p.h, "{say}: the caption past the panel");
                    for i in 0..shown {
                        let c = cell(p, i, cw);
                        assert!(c.x + c.w <= p.x + p.w && c.y + c.h <= p.y + p.h, "{say}");
                    }
                }
            }
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
