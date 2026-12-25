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

//! The desktop on the two canvases its other frames leave out: 1024x768, the
//! canvas of a 1024x768 screen with no GPU, the firmware's framebuffer alone,
//! where the compositor gives one canvas pixel per screen pixel and the shell
//! draws at its usual scale; and 3840x2160 at one canvas pixel per screen
//! pixel, a 4K panel whose EDID gives a size under 192 DPI. A 4K screen with
//! no size to read, as a framebuffer alone has, gets the 1920x1080 canvas
//! drawn twice over (compositor canvas_scale.rs), which the frames of
//! screens/ and switch/ and toasts/ already hold. Each menu, power off, the
//! bar's battery tooltip, the switcher with fifty windows and a full panel of
//! toasts, the bar running hot, at the usual Text size and at the largest. Its own binary, so its
//! scale and Text size race no other frame. SETUP_GOLDEN=update refreshes
//! the frames.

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

use desktop_screen_proofs::desk::{paint_seen, set_battery_state, text_scale};
use desktop_screen_proofs::render::prompts;
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::state::indicators::battery_text::BarIcon;
use desktop_screen_proofs::state::toast::UptimeMs;
use desktop_screen_proofs::state::LAUNCHER_APPS;
use desktop_screen_proofs::state::{track_window_opened, Context, NotifyLevel};

use golden::check;
use shot::Shot;

/// The two canvases, and the scale in quarters the shell is held to pick.
const CANVASES: [(u32, u32, u32); 2] = [(1024, 768, 4), (3840, 2160, 8)];

/// The uptime of the `demo_screen_proofs` libc shim.
const NOW: i64 = 8_049_000;

fn first_menu(c: &mut Context) {
    c.menubar.open = Some(0);
}

fn third_menu(c: &mut Context) {
    c.menubar.open = Some(2);
}

fn desk_menu(c: &mut Context) {
    c.desk_ui.desktop_menu = Some((c.width / 3, c.height / 3));
}

fn power_off(c: &mut Context) {
    c.trusted.power_off.ask();
}

fn battery_tip(c: &mut Context) {
    c.bar_tip = Some(BarIcon::Battery);
}

/// The bar as the word sets it: running hot when the frame's name says so.
fn bar(_: &mut Context) {}

/// Fifty windows, of the dock's apps in turn, each given focus in order,
/// then four presses of Alt+Tab.
fn fifty(c: &mut Context) {
    for i in 0..50u32 {
        let (pid, window_id) = (100 + i, 1);
        let app = i as usize % LAUNCHER_APPS.len().min(c.taskbar.open.len());
        track_window_opened(&mut c.taskbar, window_id, pid, app);
        c.switch.focused((pid, window_id));
    }
    for _ in 0..4 {
        c.switch.step(i64::MAX / 4, false);
    }
}

/// Three notices put up a second apart, one of each level, the last as long
/// as a toast holds.
fn three(c: &mut Context) {
    let said: [(&[u8], NotifyLevel); 3] = [
        (b"Terminal opened", NotifyLevel::Info),
        (b"Files: the disk is almost full, 300 MB left", NotifyLevel::Warn),
        (b"Files: the copy stopped, the disk is out of room", NotifyLevel::Error),
    ];
    for (i, (text, level)) in said.iter().enumerate() {
        c.toasts.push(text, *level, UptimeMs(NOW - 2000 + 1000 * i as i64));
    }
}

/// A frame: its name, the state it is drawn in, the Text size step, and
/// whether it is the bar's top quarter only.
type Drawn = (&'static str, fn(&mut Context), u8, bool);

const LARGEST: u8 = 7;

/// Every view on the 1024x768 canvas; on 3840x2160 the ones the frames of
/// screens/ hold only at 1080p.
const SMALL: [Drawn; 18] = [
    ("desktop_11_first_menu", first_menu, 1, false),
    ("desktop_12_third_menu", third_menu, 1, false),
    ("desktop_13_desk_menu", desk_menu, 1, false),
    ("desktop_14_power_off", power_off, 1, false),
    ("desktop_15_battery_tip_low_largest", battery_tip, LARGEST, true),
    ("desktop_16_battery_tip_charging", battery_tip, 1, true),
    ("desktop_17_switch_fifty", fifty, 1, false),
    ("desktop_18_switch_fifty_largest", fifty, LARGEST, false),
    ("desktop_19_toasts_three", three, 1, false),
    ("desktop_20_toasts_three_largest", three, LARGEST, false),
    ("desktop_21_power_off_largest", power_off, LARGEST, false),
    ("desktop_22_first_menu_largest", first_menu, LARGEST, false),
    ("desktop_23_third_menu_largest", third_menu, LARGEST, false),
    ("desktop_24_desk_menu_largest", desk_menu, LARGEST, false),
    ("desktop_27_running_hot", bar, 1, true),
    ("desktop_28_running_hot_largest", bar, LARGEST, true),
    ("desktop_31_plugged_in", bar, 1, true),
    ("desktop_32_plugged_in_largest", bar, LARGEST, true),
];

fn on_4k(name: &str) -> bool {
    !name.contains("menu") && !name.contains("power_off")
}

/// The battery word for a frame: 8% with the charger out for the low one,
/// 57% charging otherwise (MkBatteryStatus form 1 bits), and 57% with the
/// charger in, not charging, for the plugged in ones; a thermal zone past
/// its passive mark at 92 °C for the running hot ones (bit 15, the degrees
/// in bits 32-39).
fn battery_word(name: &str) -> i64 {
    let (present, charging, ac_online, ac_known) = (1 << 8, 1 << 9, 1 << 11, 1 << 12);
    let hot = if name.contains("running_hot") { 1 << 15 | 92 << 32 } else { 0 };
    if name.contains("plugged_in") {
        return 57 | present | ac_online | ac_known;
    }
    hot | match name.contains("low") {
        true => 8 | present | ac_known,
        false => 57 | present | charging | ac_online | ac_known,
    }
}

fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

/// The frame, and whether the prompt up in it, if any, draws every word.
fn shot((w, h, quarters): (u32, u32, u32), state: fn(&mut Context), bar: bool) -> (Shot, bool) {
    let set = |c: &mut Context| {
        assert_eq!(c.scale, quarters, "the scale the shell picks for {w}x{h}");
        set_scale(c.scale);
        state(c);
    };
    let (d, whole) = paint_seen(w, h, set, prompts::says_all);
    let px: Vec<u32> = d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
    let rows = if bar { h / 4 } else { h };
    (Shot { w, h: rows, px: px[..(w * rows) as usize].to_vec() }, whole)
}

/* One test: the scale and the Text size are one setting for the process. */
#[test]
fn the_desktop_on_a_framebuffer_canvas_and_on_4k_matches_its_goldens() {
    for canvas in CANVASES {
        for (name, state, steps, bar) in SMALL {
            if canvas.0 > 1024 && !on_4k(name) {
                continue;
            }
            text_scale::set_steps(steps);
            set_battery_state(battery_word(name));
            let (frame, whole) = shot(canvas, state, bar);
            if name.contains("power_off") {
                assert!(whole, "{name} on {}x{}: the prompt cuts a word", canvas.0, canvas.1);
            }
            check(name, &frame);
        }
    }
    text_scale::set_steps(1);
    set_battery_state(-19);
}
