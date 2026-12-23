// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The quiet boot: which boots start quietly, and its screen, the mark with
//! no lines and what a key does.

use boot_screen_proofs::bootmenu::ask;
use boot_screen_proofs::bootmenu::start_rule::{start_for, Start};
use boot_screen_proofs::display::boot::ledger::{live, MEASURE, PROOF, SIGNATURE};
use boot_screen_proofs::display::boot::quiet::set_quiet;
use boot_screen_proofs::loader::file::BootDevice;
use boot_screen_proofs::screen::shoot;

use crate::alone::alone;
use crate::checks::{pass, squares, start};
use crate::golden::check;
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

#[test]
fn a_quiet_boot_shows_the_mark_and_a_key_changes_only_the_hint() {
    alone("quiet::a_quiet_boot_shows_the_mark_and_a_key_changes_only_the_hint", || {
        set_quiet(true);
        let quiet = shoot(1920, 1080, PAD, || {
            start();
            for i in [MEASURE, SIGNATURE, PROOF] {
                pass(i);
            }
        });
        assert_eq!(squares(&quiet), [false; 5], "a quiet boot has no lines");
        check("quiet", &quiet);
        for (w, h) in MODES {
            ask(false);
            let before = shoot(w, h, PAD, live::redraw);
            ask(true);
            let after = shoot(w, h, PAD, live::redraw);
            save("quiet_asked", &after);
            let top = (0..h).find(|&y| (0..w).any(|x| before.at(x, y) != after.at(x, y)));
            assert!(top.expect("the hint changes") > h * 4 / 5, "{w}x{h}");
        }
    });
}
