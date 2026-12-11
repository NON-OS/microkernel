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

//! Verify the menu colors and repaint when high contrast is selected.

use boot_screen_proofs::bootmenu::{default_entry, paint, paint_updates, step};
use boot_screen_proofs::display::look::{set_look, CONTRAST};
use boot_screen_proofs::loader::file::BootDevice;
use boot_screen_proofs::screen::shoot;

use crate::golden::check;
use crate::menu_frame::machine;

#[test]
fn the_high_contrast_menu_has_a_black_background() {
    let sec = machine();
    let selected = step(default_entry(), true);
    for (width, height) in [(1920, 1080), (3840, 2160)] {
        let fresh = shoot(width, height, 0, || {
            set_look(CONTRAST);
            paint(selected, 9, 10, &sec, BootDevice::UsbStick);
            set_look(0);
        });
        assert_eq!(fresh.at(0, height - 2), 0);
        assert!(
            fresh.px.iter().any(|pixel| pixel & 0x00FF_FFFF == 0x00FF_FFFF),
            "high contrast white must be present"
        );
        let updated = shoot(width, height, 0, || {
            set_look(CONTRAST);
            paint_updates(&sec, selected, 9);
            set_look(0);
        });
        let first = fresh.px.iter().zip(&updated.px).position(|(a, b)| a != b);
        assert_eq!(first, None, "first differing pixel at {width}x{height}");
        check("menu_high_contrast", &fresh);
    }
}
