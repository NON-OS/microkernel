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

//! The toasts' panel full, three notices up at once, one of each level, the
//! last as long as a toast can say, on the 1080p canvas at the usual Text
//! size and at the largest: each reads whole in its box, oldest at the top.
//! Then twenty notices at once, a very long one and one of hostile text
//! (control and direction characters, a byte that is no letter, a word
//! longer than the box): each shown whole or cut cleanly by the shell, never
//! cut or clipped by the painter (the toolkit's text watch), and of the
//! twenty, three up, the rest waiting their turn, every one up in the end.
//! Its own binary, so its scale and Text size race no other frame; inside it
//! one test at a time draws (`alone`), both being one for the whole process.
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

use std::sync::{Mutex, MutexGuard, PoisonError};

use desktop_screen_proofs::desk::toolkit::text::watch;
use desktop_screen_proofs::desk::{paint_seen, text_scale, Desk};
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::state::toast::{UptimeMs, TOAST_LIFETIME_MS, TOAST_TEXT_MAX};
use desktop_screen_proofs::state::{Context, NotifyLevel};

use golden::check;
use shot::Shot;

/// The uptime of the `demo_screen_proofs` libc shim.
const NOW: i64 = 8_049_000;

const SAID: [(&[u8], NotifyLevel); 3] = [
    (b"Terminal opened", NotifyLevel::Info),
    (b"Files: the disk is almost full, 300 MB left", NotifyLevel::Warn),
    (b"Files: the copy stopped, the disk is out of room", NotifyLevel::Error),
];

static DRAWING: Mutex<()> = Mutex::new(());

/// The scale and the Text size to this test alone, until the guard is dropped.
fn alone() -> MutexGuard<'static, ()> {
    DRAWING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Three notices put up a second apart, the last just now.
fn three(c: &mut Context) {
    set_scale(c.scale);
    for (i, (text, level)) in SAID.iter().enumerate() {
        c.toasts.push(text, *level, UptimeMs(NOW - 2000 + 1000 * i as i64));
    }
}

fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

#[test]
fn a_full_panel_of_toasts_matches_its_goldens() {
    let _alone = alone();
    assert_eq!(SAID[2].0.len(), TOAST_TEXT_MAX, "the last says as much as a toast holds");
    let (w, h) = (1920, 1080);
    for (name, steps) in [("desktop_09_toasts_three", 1), ("desktop_10_toasts_three_largest", 7)] {
        text_scale::set_steps(steps);
        let (d, up) = paint_seen(w, h, three, |c| c.toasts.iter_live().count());
        assert_eq!(up, SAID.len(), "all three are up at {name}");
        let px = d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
        check(name, &Shot { w, h, px });
    }
    text_scale::set_steps(1);
}

/// Twenty notices put up in one burst, as twenty apps might at once.
fn twenty(c: &mut Context) {
    set_scale(c.scale);
    for i in 1..=20 {
        let text = format!("Notice {i:02} of 20 from an app");
        c.toasts.push(text.as_bytes(), NotifyLevel::Info, UptimeMs(NOW));
    }
}

/// A notice far longer than a toast holds.
const LONG: &[u8] = b"Files: the copy of the holiday pictures to the stick stopped halfway, \
    because the stick is full; free some room and copy the rest again";

/// A notice of hostile text: a terminal colour code, new lines and tabs, a
/// right-to-left override, a byte that is no letter, and a word longer than
/// the box.
const HOSTILE: &[u8] = b"\x1b[31mAlert\n\n\tread\xe2\x80\xae this\xff \
    Pneumonoultramicroscopicsilicovolcanoconiosisextra";

fn one(text: &'static [u8]) -> impl Fn(&mut Context) {
    move |c: &mut Context| {
        set_scale(c.scale);
        c.toasts.push(text, NotifyLevel::Warn, UptimeMs(NOW));
    }
}

/// The words of the toasts up, as the panel shows them.
fn up_of(c: &Context) -> Vec<String> {
    c.toasts.iter_live().map(|t| String::from_utf8_lossy(&t.text[..t.len]).into_owned()).collect()
}

/// What the toolkit cut, clipped or broke of the toasts' words while
/// painting; a word broken across lines is let be where `broken` allows it,
/// a word wider than the box, whose every letter is still shown.
fn cut_of(up: &[String], broken: bool) -> Vec<String> {
    let words = |t: &str| up.iter().any(|u| u.contains(t) || t.contains(u.as_str()));
    let seen = watch::take().into_iter().filter(|(k, _)| !(broken && *k == watch::Kind::Broken));
    seen.filter(|(_, t)| !t.is_empty() && words(t)).map(|(k, t)| format!("{k:?} {t:?}")).collect()
}

fn shot_of(d: &Desk, w: u32, h: u32) -> Shot {
    let px = d.chrome.iter().zip(&d.desk).map(|(&t, &u)| over(t, over(u, 0))).collect();
    Shot { w, h, px }
}

#[test]
fn twenty_at_once_a_long_one_and_hostile_text_match_their_goldens() {
    let _alone = alone();
    let (w, h) = (1920, 1080);
    type Put = Box<dyn Fn(&mut Context)>;
    let cases: [(&str, Put); 3] = [
        ("desktop_41_toasts_twenty", Box::new(twenty)),
        ("desktop_42_toast_long", Box::new(one(LONG))),
        ("desktop_43_toast_hostile", Box::new(one(HOSTILE))),
    ];
    for (name, put) in &cases {
        for (size, steps) in [("", 1), ("_largest", 7)] {
            text_scale::set_steps(steps);
            let _ = watch::take();
            let (d, (up, waiting)) = paint_seen(w, h, put, |c| (up_of(c), c.toasts.waiting()));
            assert!(!up.is_empty(), "{name}{size}: shown");
            assert!(up
                .iter()
                .all(|t| t.len() <= TOAST_TEXT_MAX && !t.chars().any(char::is_control)));
            let huge = *name == "desktop_43_toast_hostile";
            assert_eq!(
                cut_of(&up, huge),
                Vec::<String>::new(),
                "{name}{size}: the painter cut nothing"
            );
            if *name == "desktop_41_toasts_twenty" {
                assert_eq!((up.len(), waiting), (3, 17), "three up, seventeen waiting");
                assert!(up[0].starts_with("Notice 01"), "oldest first: {up:?}");
            } else {
                assert!(up[0].ends_with('\u{2026}'), "{name}: cut with an ellipsis: {up:?}");
            }
            check(&format!("{name}{size}"), &shot_of(&d, w, h));
        }
    }
    text_scale::set_steps(1);
}

#[test]
fn of_twenty_at_once_every_one_is_up_in_turn() {
    let _alone = alone();
    let (_, mut q) = paint_seen(1920, 1080, twenty, |c| c.toasts.clone());
    let mut shown: Vec<Vec<u8>> = Vec::new();
    let mut now = NOW;
    while !q.is_empty() {
        for t in q.iter_live() {
            if !shown.iter().any(|s| s[..] == t.text[..t.len]) {
                shown.push(t.text[..t.len].to_vec());
            }
        }
        now += TOAST_LIFETIME_MS;
        q.expire(UptimeMs(now));
    }
    let all: Vec<Vec<u8>> =
        (1..=20).map(|i| format!("Notice {i:02} of 20 from an app").into_bytes()).collect();
    assert_eq!(shown, all, "every one up, in the order they came");
}
