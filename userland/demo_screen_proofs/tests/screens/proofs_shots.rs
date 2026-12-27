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

//! The Proofs screens through the painter that ships, at the window the app
//! opens at and enlarged, on every mode from 1280x720 to 3840x2160.

use nonos_app_skeleton::{KEY_DOWN, KEY_END, KEY_ENTER, KEY_ESC};

use super::frame::shoot;
use super::png_file::save;
use super::proofs_scenes as scenes;
use super::proofs_steps::{enlarged, opened, press};

const SIZES: [(u32, u32); 4] = [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)];

#[test]
fn the_board_draws_in_a_window_and_enlarged_on_every_size() {
    let _alone = super::frame::alone();
    scenes::verified();
    for (w, h) in SIZES {
        let mut app = opened(w, h);
        let shot = shoot(&mut app, w, h);
        save(&format!("proofs-window-{w}x{h}"), &shot.pixels, shot.at.width);
        let large = enlarged(&mut app, w, h - h / 27);
        save(&format!("proofs-enlarged-{w}x{h}"), &large, w);
    }
}

/// The three answers over the board, for a released boot, a development
/// image and a boot that failed, at the window the app opens at.
#[test]
fn the_three_answers_draw_for_each_kind_of_boot() {
    let _alone = super::frame::alone();
    let boots: [(&str, fn()); 3] = [
        ("released", scenes::verified),
        ("development", scenes::development),
        ("failed", scenes::refused),
    ];
    for (name, scene) in boots {
        for (w, h) in [(1280, 800), (2560, 1600)] {
            scene();
            let mut app = opened(w, h);
            let shot = shoot(&mut app, w, h);
            save(&format!("proofs-answers-{name}-{w}x{h}"), &shot.pixels, shot.at.width);
        }
    }
}

/// Check it yourself on a boot that serves its real trailers: V verifies
/// both, X refuses both changed copies.
#[test]
fn check_it_yourself_verifies_a_real_boot_and_refuses_a_changed_byte() {
    let _alone = super::frame::alone();
    for (w, h) in [(1280, 800), (2560, 1600)] {
        scenes::live();
        let mut app = opened(w, h);
        let shot = shoot(&mut app, w, h);
        save(&format!("proofs-live-board-{w}x{h}"), &shot.pixels, shot.at.width);
        press(&mut app, &[u32::from(b'v')]);
        let shot = shoot(&mut app, w, h);
        save(&format!("proofs-live-verified-{w}x{h}"), &shot.pixels, shot.at.width);
        press(&mut app, &[u32::from(b'x')]);
        let shot = shoot(&mut app, w, h);
        save(&format!("proofs-live-changed-{w}x{h}"), &shot.pixels, shot.at.width);
    }
}

/// Check it yourself on a kernel that serves no trailer: what is missing,
/// and the commands for another computer.
#[test]
fn check_it_yourself_draws_what_is_missing() {
    let _alone = super::frame::alone();
    for (name, scene) in
        [("released", scenes::verified as fn()), ("development", scenes::development)]
    {
        for (w, h) in [(1280, 800), (2560, 1600)] {
            scene();
            let mut app = opened(w, h);
            press(&mut app, &[u32::from(b'v')]);
            let shot = shoot(&mut app, w, h);
            save(&format!("proofs-live-{name}-{w}x{h}"), &shot.pixels, shot.at.width);
        }
    }
}

#[test]
fn every_kind_of_boot_and_every_page_draws() {
    let _alone = super::frame::alone();
    let boots: [(&str, fn()); 7] = [
        ("verified", scenes::verified),
        ("no-tpm", scenes::no_tpm),
        ("development", scenes::development),
        ("own-keys", scenes::own_keys),
        ("refused", scenes::refused),
        ("crowded", scenes::crowded),
        ("silent", scenes::silent),
    ];
    let (w, h) = (1920, 1080);
    for (name, scene) in boots {
        scene();
        let mut app = opened(w, h);
        save(&format!("proofs-boot-{name}"), &enlarged(&mut app, w, h - 40), w);
        press(&mut app, &[KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_ENTER]);
        save(&format!("proofs-list-{name}"), &enlarged(&mut app, w, h - 40), w);
    }
    scenes::verified();
    for line in 0..11 {
        let mut app = opened(w, h);
        press(&mut app, &vec![KEY_DOWN; line]);
        press(&mut app, &[KEY_ENTER]);
        let shot = shoot(&mut app, w, h);
        save(&format!("proofs-page-{line:02}"), &shot.pixels, shot.at.width);
    }
    let mut app = opened(w, h);
    press(&mut app, &[u32::from(b'q')]);
    let shot = shoot(&mut app, w, h);
    save("proofs-code", &shot.pixels, shot.at.width);
    press(&mut app, &[KEY_ESC, KEY_END]);
    let shot = shoot(&mut app, w, h);
    save("proofs-board-end", &shot.pixels, shot.at.width);
    press(&mut app, &[KEY_ESC]);
    let mut app = opened(w, h);
    press(&mut app, &[KEY_DOWN; 5]);
    press(&mut app, &[KEY_ENTER, KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_ENTER]);
    let shot = shoot(&mut app, w, h);
    save("proofs-program", &shot.pixels, shot.at.width);
}
