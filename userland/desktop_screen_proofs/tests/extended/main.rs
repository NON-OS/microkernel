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
//! A second display plugged in beside the first with the displays extended:
//! the compositor's canvas is both side by side, output 0 at the left
//! (compositor display/layout_rule.rs). The bar, its tooltip and the
//! notices stay on the first display, drawn as on that display by itself,
//! and nothing of the shell's chrome is on the second; a second display taller than the first leaves the
//! shell's scale the first one's. Pulled out, the desktop is the one display
//! again. Its own binary: the scale and the Text size are the process's.
//! SETUP_GOLDEN=update refreshes the frames.

// The frames here are of the desktop with no dock (Cargo.toml).
#![cfg(not(feature = "desktop-dock"))]

#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use desktop_screen_proofs::desk::{paint_seen, set_battery_state, Desk};
use desktop_screen_proofs::render::layout::menubar_height;
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::state::indicators::battery_text::BarIcon;
use desktop_screen_proofs::state::main_display::{main_of, main_size};
use desktop_screen_proofs::state::toast::UptimeMs;
use desktop_screen_proofs::state::{Context, NotifyLevel};

use golden::check;
use shot::Shot;

/// The uptime of the `demo_screen_proofs` libc shim.
const NOW: i64 = 8_049_000;

/// The first display, 1080p.
const FIRST: (u32, u32) = (1920, 1080);

/// Two 1080p displays; a 1080p one with a 1440p one at one to one.
const SIDE: (u32, u32) = (3840, 1080);
const TALL: (u32, u32) = (4480, 1440);

/// The desktop on `canvas` with the first display `main`, 57% charging, the
/// battery's tooltip up, and two notices.
fn desk(canvas: (u32, u32), main: Option<(u32, u32)>) -> (Desk, u32) {
    set_battery_state(57 | 1 << 8 | 1 << 9 | 1 << 11 | 1 << 12);
    let set = |c: &mut Context| {
        c.set_main(main);
        set_scale(c.scale);
        c.bar_tip = Some(BarIcon::Battery);
        let said: [(&[u8], NotifyLevel); 2] = [
            (b"Display connected", NotifyLevel::Info),
            (b"Files: the disk is almost full, 300 MB left", NotifyLevel::Warn),
        ];
        for (i, (text, level)) in said.iter().enumerate() {
            c.toasts.push(text, *level, UptimeMs(NOW - 1000 + 1000 * i as i64));
        }
    };
    paint_seen(canvas.0, canvas.1, set, |c| c.scale)
}

fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

/// The columns `x0..x1` of rows `0..rows` of the chrome over the desk.
fn part(d: &Desk, w: u32, (x0, x1): (u32, u32), rows: u32) -> Shot {
    let mut px = Vec::with_capacity(((x1 - x0) * rows) as usize);
    for y in 0..rows {
        for x in x0..x1 {
            let i = (y * w + x) as usize;
            px.push(over(d.chrome[i], over(d.desk[i], 0)));
        }
    }
    Shot { w: x1 - x0, h: rows, px }
}

/// The first chrome pixel drawn at or right of `x0` in rows `0..rows`.
fn chrome_from(d: &Desk, w: u32, x0: u32, rows: u32) -> Option<(u32, u32)> {
    (0..rows)
        .flat_map(|y| (x0..w).map(move |x| (x, y)))
        .find(|&(x, y)| d.chrome[(y * w + x) as usize] >> 24 != 0)
}

#[test]
fn output_zero_is_the_main_display_only_while_extended() {
    let two = [(0, 0, 1920, 1080), (1920, 0, 1920, 1080)];
    assert_eq!(main_of(&two, SIDE), Some(FIRST));
    assert_eq!(main_of(&two[..1], FIRST), None, "pulled out: the one display is the canvas");
    assert_eq!(main_of(&[(0, 0, 3840, 1080), (0, 0, 3840, 1080)], SIDE), None, "mirrored");
    assert_eq!(main_of(&[(1920, 0, 1920, 1080), (0, 0, 1920, 1080)], SIDE), None);
    assert_eq!(main_of(&[(0, 0, 0, 1080), (0, 0, 1920, 1080)], SIDE), None);
    assert_eq!(main_of(&[(0, 0, 4000, 1080), (0, 0, 1920, 1080)], SIDE), None, "past the canvas");
    assert_eq!(main_of(&[], SIDE), None);
    assert_eq!(main_size(Some(FIRST), SIDE), FIRST);
    assert_eq!(main_size(None, SIDE), SIDE);
    // Pulled out before the shell read the displays again.
    assert_eq!(main_size(Some((2560, 1440)), FIRST), FIRST);
}

/* One test for the frames: the scale and the Text size are the process's. */
#[test]
fn the_bar_and_notices_stay_on_the_first_display_plugged_in_and_pulled_out() {
    let (alone, q) = desk(FIRST, None);
    let rows = menubar_height() * 3;
    for (canvas, name) in [(SIDE, "beside"), (TALL, "taller")] {
        let (d, scale) = desk(canvas, Some(FIRST));
        assert_eq!(scale, q, "{name}: the second display changed the shell's scale");
        assert_eq!(chrome_from(&d, canvas.0, FIRST.0, canvas.1), None, "{name}: on the second");
        let first = part(&d, canvas.0, (0, FIRST.0), FIRST.1);
        let lone = part(&alone, FIRST.0, (0, FIRST.0), FIRST.1);
        assert!(first.px == lone.px, "{name}: the first display differs from it alone");
    }
    let (d, _) = desk(SIDE, Some(FIRST));
    check("desktop_33_extended_bar", &part(&d, SIDE.0, (0, SIDE.0), rows));
    // Pulled out: the shell's main no longer fits, and the bar is the one
    // display's again.
    let (back, _) = desk(FIRST, Some(SIDE));
    assert!(back.chrome == alone.chrome, "pulled out: not the desktop alone");
    set_battery_state(-19);
}
