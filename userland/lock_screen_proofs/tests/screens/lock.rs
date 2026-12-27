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

//! The lock screen locked, typed into, checking, after wrong entries with a
//! wait, with the keyring silent, and the prompts that choose and change the
//! passphrase, each drawn on the canvas of a 1080p, 1440p and 2160p panel at
//! the scale the shell picks for it. Then the battery under the field:
//! low at the largest Text size and charging at the usual, on the 1080p
//! canvas, and nothing at all where there is no battery, as in every frame
//! above.

use lock_screen_proofs::desk::{paint_seen, set_battery_state, text_scale, Desk};
use lock_screen_proofs::render::ui_font::set_scale;
use lock_screen_proofs::state::lock::keys::KEY_ENTER;
use lock_screen_proofs::state::lock::{Checked, Choose, Mark, Purpose};
use lock_screen_proofs::state::Context;

use crate::golden::check;
use crate::shot::Shot;
use crate::wallpaper_mount::wallpaper;

/// Each canvas and the scale, in quarters, the shell is held to pick for it.
const CANVASES: [(u32, u32, u32); 3] = [(1920, 1080, 5), (2560, 1440, 6), (3840, 2160, 8)];

/// The wallpaper of a machine nobody chose one on.
const DEFAULT: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-data/wallpapers/nonos-chip.jpg");

/// The shell clock as the libc shim keeps it, in uptime milliseconds.
const NOW_MS: i64 = 8_049_000;

fn typed(c: &mut Context, word: &str) {
    for ch in word.chars() {
        c.lock.screen.key(u32::from(ch), NOW_MS);
    }
}

/// A machine whose keyring holds a passphrase, locked.
fn locked(c: &mut Context) {
    c.lock.verifier.standing(true, b"record");
    c.lock.screen.lock();
}

fn typing(c: &mut Context) {
    locked(c);
    typed(c, "harbour");
}

fn checking(c: &mut Context) {
    typing(c);
    c.lock.screen.key(KEY_ENTER, NOW_MS);
}

fn wrong_wait(c: &mut Context) {
    checking(c);
    c.lock.screen.answered(Checked::Wrong { failures: 3, wait_ms: 30_000 }, NOW_MS);
}

fn no_answer(c: &mut Context) {
    checking(c);
    c.lock.screen.answered(Checked::Unavailable, NOW_MS);
}

fn choose_first(c: &mut Context) {
    let mut p = Choose::new(Purpose::First);
    "tidewater".chars().for_each(|ch| _ = p.key(u32::from(ch)));
    c.lock.choose = Some(p);
}

fn choose_change(c: &mut Context) {
    c.lock.choose = Some(Choose::new(Purpose::Change));
}

/// The battery state word's bits, as the kernel reports them (MkBatteryStatus
/// form 1): present, charging, the charger in, the charger known, and the
/// minutes left under their known bit.
const PRESENT: i64 = 1 << 8;
const CHARGING: i64 = 1 << 9;
const AC_ONLINE: i64 = 1 << 11;
const AC_KNOWN: i64 = 1 << 12;
const MINUTES_KNOWN: i64 = 1 << 13;

const fn minutes(m: i64) -> i64 {
    MINUTES_KNOWN | (m << 16)
}

/// 8%, the charger known and out: low; the word says no direction, so no
/// time left is said.
const LOW: i64 = 8 | PRESENT | AC_KNOWN;

/// 57%, on the charger and charging, 77 minutes to full.
const ON_CHARGE: i64 = 57 | PRESENT | CHARGING | AC_ONLINE | AC_KNOWN | minutes(77);

/// The battery frames: a name, the Text size step (the largest when none),
/// and the battery word.
const BATTERY: [(&str, Option<u8>, i64); 2] =
    [("lock_08_battery_low_largest", None, LOW), ("lock_09_battery_charging", Some(1), ON_CHARGE)];

/// The compositor said the layer is marked and the wallpaper service runs.
fn through(c: &mut Context) {
    c.lock.mark = Mark::On;
    c.lock.picture.look(7);
    locked(c);
}

fn through_wrong_wait(c: &mut Context) {
    through(c);
    wrong_wait(c);
}

/// A frame name and the state it is drawn in.
type Drawn = (&'static str, fn(&mut Context));

const STATES: [Drawn; 7] = [
    ("lock_01_locked", locked),
    ("lock_02_typing", typing),
    ("lock_03_checking", checking),
    ("lock_04_wrong_wait", wrong_wait),
    ("lock_05_no_answer", no_answer),
    ("lock_06_choose_first", choose_first),
    ("lock_07_choose_change", choose_change),
];

const THROUGH: [Drawn; 2] =
    [("lock_10_picture", through), ("lock_11_picture_wait", through_wrong_wait)];

/// The chrome over the desk, as the compositor stacks the two; where both
/// are clear the wallpaper would show, and the frame is black there.
fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

fn shot((w, h, quarters): (u32, u32, u32), state: fn(&mut Context)) -> Shot {
    let d = drawn((w, h, quarters), state);
    let px = d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
    Shot { w, h, px }
}

fn drawn((w, h, quarters): (u32, u32, u32), state: fn(&mut Context)) -> Desk {
    let set = |c: &mut Context| {
        assert_eq!(c.scale, quarters, "the scale the shell picks for {w}x{h}");
        set_scale(c.scale);
        state(c);
    };
    paint_seen(w, h, set, |_| ()).0
}

/// Under the mark the compositor draws the picture and not the icons.
fn over_picture((w, h, quarters): (u32, u32, u32), state: fn(&mut Context)) -> Shot {
    let (d, under) = (drawn((w, h, quarters), state), wallpaper(DEFAULT, w, h));
    let px = d.chrome.iter().zip(&under).map(|(&t, &u)| over(t, u)).collect();
    Shot { w, h, px }
}

/* One test: the scale is one setting for the process. */
#[test]
fn the_lock_screen_and_its_prompts_match_their_goldens_on_each_canvas() {
    for canvas in CANVASES {
        for (name, state) in STATES {
            check(name, &shot(canvas, state));
        }
    }
    for (name, step, word) in BATTERY {
        text_scale::set_steps(step.unwrap_or(text_scale::step_count() - 1));
        set_battery_state(word);
        check(name, &shot(CANVASES[0], locked));
    }
    text_scale::set_steps(text_scale::step_count() - 1);
    set_battery_state(LOW);
    check("lock_12_picture_battery_low_largest", &over_picture(CANVASES[0], through));
    text_scale::set_steps(1);
    set_battery_state(-19);
    for (name, state) in THROUGH {
        check(name, &over_picture(CANVASES[0], state));
    }
}
