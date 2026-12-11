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

//! Still motion draws the first complete menu frame without an intro.

use boot_screen_proofs::bootmenu::{default_entry, paint, paint_initial};
use boot_screen_proofs::display::look::{set_look, CONTRAST, LARGE, STILL};
use boot_screen_proofs::loader::file::BootDevice;
use boot_screen_proofs::screen::shoot;

use crate::menu_frame::machine;

#[test]
fn the_initial_still_menu_is_already_settled() {
    let sec = machine();
    for (width, height) in [(1920, 1080), (3840, 2160)] {
        for look in [STILL, STILL | LARGE | CONTRAST] {
            let initial = shoot(width, height, 0, || {
                set_look(look);
                paint_initial(&sec);
                set_look(0);
            });
            let settled = shoot(width, height, 0, || {
                set_look(look);
                paint(default_entry(), 10, 10, &sec, BootDevice::UsbStick);
                set_look(0);
            });
            let difference = initial.px.iter().zip(&settled.px).position(|(a, b)| a != b);
            assert_eq!(difference, None, "first differing pixel at {width}x{height}");
        }
    }
}
