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

//! The desktop with its first and its third menubar menu open, with the
//! menu of the desk open, and asking whether to power off, each drawn on
//! the canvas of a 1080p, 1440p and 2160p panel at the scale the shell
//! picks for it. Then the bar with its battery tooltip open, the battery
//! low at the largest Text size and charging at the usual, on the 1080p
//! canvas: the top quarter of the frame, where the bar and its tooltip are.
//! And the speaker the bar shows while sound plays: quiet with its tooltip,
//! loud, muted with its tooltip, and struck through with its tooltip where
//! no sound device was found.

use desktop_screen_proofs::desk::toolkit::widgets::Tooltip;
use desktop_screen_proofs::desk::{paint_seen, set_battery_state, text_scale};
use desktop_screen_proofs::render::desktop_icons::bare as bare_now;
use desktop_screen_proofs::render::desktop_icons::begin::{begin_rect, shows_whole, BEGIN_WORDS};
use desktop_screen_proofs::render::measure_aa::measure_aa;
use desktop_screen_proofs::render::tip_view::TIP_MAX_W;
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::render::ui_font::UI_PX;
use desktop_screen_proofs::state::indicators::battery_text::BarIcon;
use desktop_screen_proofs::state::indicators::battery_text::{
    battery_spoken, Ac, Battery, TimeLeft, SPOKEN_MAX,
};
use desktop_screen_proofs::state::volume::Speaker;
use desktop_screen_proofs::state::{track_window_closed, track_window_opened, Context};
use nonos_audio_proto::{MasterVolume, OUTPUT_NO_DEVICE};

use crate::golden::check;
use crate::shot::Shot;

/// Each canvas and the scale, in quarters, the shell is held to pick for it.
const CANVASES: [(u32, u32, u32); 3] = [(1920, 1080, 5), (2560, 1440, 6), (3840, 2160, 8)];

fn first_menu(c: &mut Context) {
    c.menubar.open = Some(0);
}

fn third_menu(c: &mut Context) {
    c.menubar.open = Some(2);
}

/// The menu of the desk, opened by a right click a third of the way across.
fn desk_menu(c: &mut Context) {
    c.desk_ui.desktop_menu = Some((c.width / 3, c.height / 3));
}

fn power_off(c: &mut Context) {
    c.trusted.power_off.ask();
}

/// The battery state word's bits, as the kernel reports them (MkBatteryStatus
/// form 1): present, charging, discharging, the charger in, the charger
/// known, and the minutes left under their known bit.
const PRESENT: i64 = 1 << 8;
const CHARGING: i64 = 1 << 9;
const DISCHARGING: i64 = 1 << 10;
const AC_ONLINE: i64 = 1 << 11;
const AC_KNOWN: i64 = 1 << 12;
const MINUTES_KNOWN: i64 = 1 << 13;

const fn minutes(m: i64) -> i64 {
    MINUTES_KNOWN | (m << 16)
}

/// The battery frames: a name, the Text size step (the largest when none),
/// and the battery word: 8% with the charger out, 23 minutes left; 57%
/// charging, 77 minutes to full.
const BATTERY: [(&str, Option<u8>, i64); 2] = [
    (
        "desktop_05_battery_tip_low_largest",
        None,
        8 | PRESENT | DISCHARGING | AC_KNOWN | minutes(23),
    ),
    (
        "desktop_06_battery_tip_charging",
        Some(1),
        57 | PRESENT | CHARGING | AC_ONLINE | AC_KNOWN | minutes(77),
    ),
];

/// A thermal zone past its passive mark at 92 °C, as the ACPI service
/// carries it in the battery word (bit 15, the degrees in bits 32-39): the
/// bar says so left of the battery.
const RUNNING_HOT: i64 = 1 << 15 | 92 << 32;

/// The bar, as the word sets it.
fn bar(_: &mut Context) {}

/// The heat frames: a name and the Text size step (the largest when none),
/// on a battery at 57% discharging with 77 minutes left.
/// The charger frames: a name and the Text size step (the largest when
/// none), on a battery at 57% with the charger in and not charging, as a
/// battery its firmware holds is: the bar says "57% Plugged in".
const PLUGGED: [(&str, Option<u8>); 2] =
    [("desktop_29_plugged_in", Some(1)), ("desktop_30_plugged_in_largest", None)];

const HEAT: [(&str, Option<u8>); 2] =
    [("desktop_25_running_hot", Some(1)), ("desktop_26_running_hot_largest", None)];

fn playing(c: &mut Context, level: u8, muted: bool) {
    c.readings.sound = Some(Speaker::Playing(MasterVolume { level, muted }));
}

/// At 30, one wave, the pointer on it: "Volume 30%".
fn speaker_quiet_tip(c: &mut Context) {
    playing(c, 30, false);
    c.bar_tip = Some(BarIcon::Sound);
}

/// At 80, two waves.
fn speaker_loud(c: &mut Context) {
    playing(c, 80, false);
}

/// Muted at 80, a cross for the waves, the pointer on it: "Muted".
fn speaker_muted_tip(c: &mut Context) {
    playing(c, 80, true);
    c.bar_tip = Some(BarIcon::Sound);
}

/// No sound device found, the pointer on it: "No sound device".
fn no_sound_device_tip(c: &mut Context) {
    c.readings.sound = Some(Speaker::Silent(OUTPUT_NO_DEVICE));
    c.bar_tip = Some(BarIcon::Sound);
}

const SPEAKER: [Drawn; 4] = [
    ("desktop_34_speaker_quiet_tip", speaker_quiet_tip),
    ("desktop_35_speaker_loud", speaker_loud),
    ("desktop_36_speaker_muted_tip", speaker_muted_tip),
    ("desktop_37_no_sound_device_tip", no_sound_device_tip),
];

/// The pointer on the bar's battery, its tooltip showing.
fn battery_tip(c: &mut Context) {
    c.bar_tip = Some(BarIcon::Battery);
}

/// Every line the battery can be said in, for every charge and charger, and
/// each length of time left: under five minutes, minutes, one hour, hours,
/// hours and minutes up to the longest, 23 hours 50, and unknown.
fn every_battery_line() -> Vec<String> {
    let mut all = Vec::new();
    let mut times = vec![
        TimeLeft::Idle,
        TimeLeft::EmptyUnknown,
        TimeLeft::FullUnknown,
        TimeLeft::EmptyCalculating,
        TimeLeft::FullCalculating,
    ];
    for m in [3, 45, 60, 70, 600, 610, 23 * 60 + 50, 24 * 60] {
        times.extend([TimeLeft::ToEmpty(m), TimeLeft::ToFull(m)]);
    }
    for ac in [Ac::Online, Ac::Offline, Ac::Unknown] {
        let mut readings = vec![Battery::None, Battery::Unavailable, Battery::Impossible];
        for p in 0..=100 {
            readings.extend([Battery::Percent(p), Battery::Charging(p)]);
        }
        for b in readings {
            for &t in &times {
                let mut buf = [0u8; SPOKEN_MAX];
                let n = battery_spoken(b, ac, t, &mut buf);
                all.push(String::from_utf8(buf[..n].to_vec()).unwrap());
            }
        }
    }
    all.sort();
    all.dedup();
    all
}

/// At the largest Text size on every canvas, every battery line is whole in
/// the bar's tooltip, which cuts a line wider than `TIP_MAX_W`, and on the
/// lock screen, which cuts one wider than the screen.
fn every_battery_line_is_whole_at_the_largest_text() {
    text_scale::set_steps(text_scale::step_count() - 1);
    for (w, h, quarters) in CANVASES {
        set_scale(quarters);
        for line in every_battery_line() {
            let wide = Tooltip::new(&line).max_width(w).size().0;
            let tip = Tooltip::new(&line).max_width(TIP_MAX_W).size().0;
            assert_eq!(tip, wide, "{w}x{h}: {line:?} is cut in the tooltip");
            let on_lock = measure_aa(&line, UI_PX);
            assert!(on_lock <= w, "{w}x{h}: {line:?} is {on_lock} px on the lock screen");
        }
    }
    text_scale::set_steps(1);
}

/// The top quarter of `s`: the bar, and a tooltip below it.
fn top(s: Shot) -> Shot {
    let h = s.h / 4;
    Shot { w: s.w, h, px: s.px[..(s.w * h) as usize].to_vec() }
}

/// A frame name and the state it is drawn in.
type Drawn = (&'static str, fn(&mut Context));

const STATES: [Drawn; 4] = [
    ("desktop_01_first_menu", first_menu),
    ("desktop_02_third_menu", third_menu),
    ("desktop_03_desk_menu", desk_menu),
    ("desktop_04_power_off", power_off),
];

/// The chrome over the desk, as the compositor stacks the two; where both
/// are clear the wallpaper would show, and the frame is black there.
fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

fn shot((w, h, quarters): (u32, u32, u32), state: fn(&mut Context)) -> Shot {
    let set = |c: &mut Context| {
        assert_eq!(c.scale, quarters, "the scale the shell picks for {w}x{h}");
        set_scale(c.scale);
        state(c);
    };
    let (d, ()) = paint_seen(w, h, set, |_| ());
    let px = d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
    Shot { w, h, px }
}

/// The bottom quarter of `s`: the foot of the desk.
fn foot(s: Shot) -> Shot {
    let h = s.h / 4;
    let from = (s.w * (s.h - h)) as usize;
    Shot { w: s.w, h, px: s.px[from..].to_vec() }
}

/// No window open, as the desktop first comes up.
fn bare(_: &mut Context) {}

/// The Terminal's window open.
fn one_window(c: &mut Context) {
    c.taskbar.open[0] = true;
}

/// A window opened or closed changes the desk only when it is the first
/// open or the last one's close; the shell shows the whole frame for those
/// and the dock's or the menubar's part for the rest.
fn the_first_window_and_the_last_close_show_the_whole_frame() {
    type Change = fn(&mut Context);
    let changes: [Change; 4] = [
        |c| track_window_opened(&mut c.taskbar, 7, 70, 0),
        |c| track_window_opened(&mut c.taskbar, 8, 80, 1),
        |c| {
            let _ = track_window_closed(&mut c.taskbar, 70, 7);
        },
        |c| {
            let _ = track_window_closed(&mut c.taskbar, 80, 8);
        },
    ];
    let mut seen = Vec::new();
    let set = |c: &mut Context| {
        set_scale(5);
        for change in changes {
            let was = bare_now(c);
            change(c);
            seen.push(shows_whole(was, c));
        }
    };
    let _ = paint_seen(1920, 1080, set, |_| ());
    assert_eq!(seen, [true, false, false, true], "first open, second, one closed, last");
}

/// The bare desk says where to begin, at its foot below every entry, whole
/// at the largest Text size on every canvas and the smallest panel; the
/// first window takes the line away and leaves the desk clear there, and a
/// prompt that holds the keys hides it while it is up.
fn the_bare_desk_says_where_to_begin() {
    let canvases = CANVASES.iter().copied().chain([(1024, 768, 4)]);
    for step in [1, text_scale::step_count() - 1] {
        text_scale::set_steps(step);
        for (w, h, quarters) in canvases.clone() {
            let set = |c: &mut Context| {
                set_scale(quarters);
                bare(c);
            };
            let (d, r) = paint_seen(w, h, set, begin_rect);
            let r = r.expect("a bare desk says where to begin");
            let wide = measure_aa(BEGIN_WORDS, desktop_screen_proofs::render::ui_font::LABEL_PX);
            assert!(r.w > wide && r.x > 0 && r.x + r.w < w, "{w}x{h} step {step}: {r:?}");
            assert!(r.y + r.h <= h, "{w}x{h} step {step}: {r:?} past the foot");
            let lit = (r.y..r.y + r.h).any(|y| d.desk[(y * w + r.x + r.w / 2) as usize] != 0);
            assert!(lit, "{w}x{h} step {step}: nothing drawn at {r:?}");
            let set = |c: &mut Context| {
                set_scale(quarters);
                one_window(c);
            };
            let (d, gone) = paint_seen(w, h, set, begin_rect);
            assert_eq!(gone, None, "{w}x{h}: the line stays with a window open");
            let clear = (r.y..r.y + r.h)
                .all(|y| (r.x..r.x + r.w).all(|x| d.desk[(y * w + x) as usize] == 0));
            assert!(clear, "{w}x{h} step {step}: the desk foot is not clear with a window open");
        }
    }
    text_scale::set_steps(1);
    the_first_window_and_the_last_close_show_the_whole_frame();
    let set = |c: &mut Context| {
        set_scale(5);
        power_off(c);
    };
    let (_, held) = paint_seen(1920, 1080, set, begin_rect);
    assert_eq!(held, None, "the line names a chord the shell holds under a prompt");
    check("desktop_44_bare_begin", &foot(shot(CANVASES[0], bare)));
    check("desktop_45_one_window", &foot(shot(CANVASES[0], one_window)));
}

/* One test: the scale is one setting for the process. */
#[test]
fn the_desktop_menus_and_power_off_match_their_goldens_on_each_canvas() {
    for canvas in CANVASES {
        for (name, state) in STATES {
            check(name, &shot(canvas, state));
        }
    }
    every_battery_line_is_whole_at_the_largest_text();
    for (name, step, word) in BATTERY {
        text_scale::set_steps(step.unwrap_or(text_scale::step_count() - 1));
        set_battery_state(word);
        check(name, &top(shot(CANVASES[0], battery_tip)));
    }
    set_battery_state(57 | PRESENT | DISCHARGING | AC_KNOWN | minutes(77) | RUNNING_HOT);
    for (name, step) in HEAT {
        text_scale::set_steps(step.unwrap_or(text_scale::step_count() - 1));
        check(name, &top(shot(CANVASES[0], bar)));
    }
    set_battery_state(57 | PRESENT | AC_ONLINE | AC_KNOWN);
    for (name, step) in PLUGGED {
        text_scale::set_steps(step.unwrap_or(text_scale::step_count() - 1));
        check(name, &top(shot(CANVASES[0], bar)));
    }
    text_scale::set_steps(1);
    set_battery_state(57 | PRESENT | DISCHARGING | AC_KNOWN | minutes(77));
    for (name, state) in SPEAKER {
        check(name, &top(shot(CANVASES[0], state)));
    }
    set_battery_state(-19);
    the_bare_desk_says_where_to_begin();
}
