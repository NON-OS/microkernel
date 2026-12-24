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

//! The Proofs screens against the pictures in tests/goldens, compared as the
//! first-boot setup compares its own (golden.rs of setup_screen_proofs).
//! SETUP_GOLDEN=update writes them again.

use nonos_app_skeleton::{App, KEY_DOWN, KEY_ENTER};

use super::golden::check;
use super::proofs_scenes as scenes;
use super::proofs_steps::{enlarged, opened, press};
use super::shot::Shot;

/// `scene` after `keys`, enlarged on a `w` by `h` display.
fn drawn(scene: fn(), keys: &[u32], (w, h): (u32, u32)) -> Shot {
    scene();
    let mut app = opened(w, h);
    press(&mut app, keys);
    Shot { w, h, px: enlarged(&mut app, w, h) }
}

#[test]
fn the_proofs_screens_are_the_ones_looked_at() {
    let _alone = super::frame::alone();
    let hd = (1920, 1080);
    let list = [KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_ENTER];
    check("proofs_verified", &drawn(scenes::verified, &[], hd));
    check("proofs_verified", &drawn(scenes::verified, &[], (1280, 720)));
    check("proofs_no_tpm", &drawn(scenes::no_tpm, &[], hd));
    check("proofs_development", &drawn(scenes::development, &[], hd));
    check("proofs_own_keys", &drawn(scenes::own_keys, &[], hd));
    let signature = [KEY_DOWN, KEY_ENTER];
    check("proofs_own_keys_signature", &drawn(scenes::own_keys, &signature, hd));
    check("proofs_refused", &drawn(scenes::refused, &[], hd));
    check("proofs_silent", &drawn(scenes::silent, &[], hd));
    check("proofs_programs", &drawn(scenes::crowded, &list, hd));
    check("proofs_step", &drawn(scenes::verified, &list[2..], hd));
}

#[test]
fn a_small_window_keeps_esc_the_time_and_a_long_name_inside_the_page() {
    let _alone = super::frame::alone();
    let small = (640, 480);
    let list = [KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_ENTER];
    check("proofs_small", &drawn(scenes::verified, &[], small));
    let page = [&list[..], &[KEY_DOWN, KEY_ENTER]].concat();
    let shot = drawn(scenes::long_name, &page, small);
    check("proofs_long_name", &shot);
    // Between the margin and the bar of the scroll nothing is drawn.
    let last = |y: u32| (y * 640 + 606) as usize..(y * 640 + 630) as usize;
    assert!((0..420).all(|y| shot.px[last(y)].iter().all(|p| *p == shot.px[0])));
}

#[test]
fn a_copy_the_clipboard_did_not_take_is_said_and_a_tick_keeps_it() {
    let _alone = super::frame::alone();
    scenes::verified();
    let mut app = opened(1280, 720);
    let before = enlarged(&mut app, 1280, 720);
    press(&mut app, &[u32::from(b'c')]);
    let said = enlarged(&mut app, 1280, 720);
    assert!(before != said, "the foot says what a copy names");
    press(&mut app, &[u32::from(b'c')]);
    let warned = said;
    let said = enlarged(&mut app, 1280, 720);
    assert!(warned != said && before != said, "and then what became of it");
    app.on_tick();
    assert!(enlarged(&mut app, 1280, 720) == said);
}
