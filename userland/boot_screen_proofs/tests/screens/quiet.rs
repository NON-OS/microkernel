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

//! The quiet boot: which boots start quietly, and the quiet screen at every
//! mode, its bar following the steps done and its hint following a key.

use boot_screen_proofs::bootmenu::start_rule::{start_for, Start};
use boot_screen_proofs::display::boot::quiet::{draw_quiet, draw_quiet_hint, quiet};
use boot_screen_proofs::loader::file::BootDevice;
use boot_screen_proofs::screen::{shoot, Shot};

use crate::golden::check;
use crate::ink::{assert_inside, changed, ground, inked};
use crate::modes::{MODES, PAD};
use crate::png::save;

#[test]
fn only_an_installed_machine_after_a_clean_boot_starts_quietly() {
    assert_eq!(start_for(BootDevice::InternalDisk, false, false), Start::Quiet);
    assert_eq!(start_for(BootDevice::InternalDisk, true, false), Start::MenuFirst);
    for refused in [false, true] {
        assert_eq!(start_for(BootDevice::UsbStick, refused, false), Start::MenuFirst);
        assert_eq!(start_for(BootDevice::ThisDisk, refused, false), Start::MenuFirst);
    }
}

#[test]
fn release_media_start_quietly_everywhere_but_after_a_refusal() {
    for boot in [BootDevice::InternalDisk, BootDevice::UsbStick, BootDevice::ThisDisk] {
        assert_eq!(start_for(boot, false, true), Start::Quiet);
        assert_eq!(start_for(boot, true, true), Start::MenuFirst);
    }
}

fn frame(w: u32, h: u32, done: u32, failed: bool) -> Shot {
    shoot(w, h, PAD, || draw_quiet(done, 10, failed, false))
}

#[test]
fn the_quiet_screen_fits_every_mode() {
    for (w, h) in MODES {
        let shot = frame(w, h, 4, false);
        save("quiet", &shot);
        assert_inside("quiet", &shot, inked(&shot, &ground(w, h)).expect("drawn"));
    }
}

#[test]
fn the_bar_grows_with_the_steps_done_and_turns_red_on_a_failure() {
    let (w, h) = (1920, 1080);
    let mut bar = (0, 0, 0);
    shoot(w, h, 0, || bar = quiet().bar);
    let (x, y, bw) = bar;
    let lit = |s: &Shot| (x..x + bw).filter(|&px| s.at(px, y) == 0x0066_FFFF).count();
    let (none, half, all) = (frame(w, h, 0, false), frame(w, h, 5, false), frame(w, h, 10, false));
    assert!(lit(&none) < lit(&half) && lit(&half) < lit(&all), "the bar grows");
    let red = frame(w, h, 3, true);
    assert!((x..x + bw).any(|px| red.at(px, y) == 0x00FF_5A5F), "a failed step reddens the bar");
}

#[test]
fn a_key_changes_only_the_hint() {
    let (w, h) = (1920, 1080);
    let before = frame(w, h, 4, false);
    let after = shoot(w, h, PAD, || {
        draw_quiet(4, 10, false, false);
        draw_quiet_hint(true);
    });
    let whole = shoot(w, h, PAD, || draw_quiet(4, 10, false, true));
    assert_eq!(changed(&after, &whole), 0, "the hint alone draws what the whole screen does");
    assert!(changed(&before, &after) > 0, "the hint changes");
    let top =
        (0..h).find(|&y| (0..w).any(|x| before.at(x, y) != after.at(x, y))).expect("a change");
    assert!(top > h * 4 / 5, "a key changed row {top}, above the hint");
    save("quiet_asked", &after);
}

#[test]
fn the_quiet_screen_matches_its_goldens() {
    for (w, h) in [(1920, 1080), (3840, 2160)] {
        check("quiet", &frame(w, h, 6, false));
    }
}
