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
//! the scale the shell picks for it.

use lock_screen_proofs::desk::paint_seen;
use lock_screen_proofs::render::ui_font::set_scale;
use lock_screen_proofs::state::lock::keys::KEY_ENTER;
use lock_screen_proofs::state::lock::{Checked, Choose, Purpose};
use lock_screen_proofs::state::Context;

use crate::golden::check;
use crate::shot::Shot;

/// Each canvas and the scale, in quarters, the shell is held to pick for it.
const CANVASES: [(u32, u32, u32); 3] = [(1920, 1080, 5), (2560, 1440, 6), (3840, 2160, 8)];

/// The shell clock as the libc shim keeps it, in uptime milliseconds.
const NOW_MS: i64 = 8_049_000;

fn typed(c: &mut Context, word: &str) {
    for ch in word.chars() {
        c.lock.screen.key(u32::from(ch), NOW_MS);
    }
}

fn locked(c: &mut Context) {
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

/* One test: the scale is one setting for the process. */
#[test]
fn the_lock_screen_and_its_prompts_match_their_goldens_on_each_canvas() {
    for canvas in CANVASES {
        for (name, state) in STATES {
            check(name, &shot(canvas, state));
        }
    }
}
