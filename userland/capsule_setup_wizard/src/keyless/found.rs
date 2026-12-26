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

/*
 * The keyboard drivers that run, by the services they serve: the PS/2
 * driver serves its name only once the controller answered its bring-up,
 * and the USB HID driver once the controllers are read.
 */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /* The built-in (PS/2) keyboard's controller answered. */
    pub built_in: bool,
    /* The USB input driver runs. */
    pub usb: bool,
}

pub fn look() -> Found {
    let up = |name: &[u8]| nonos_libc::slice::service::service_lookup_into(name, None, None) >= 0;
    Found { built_in: up(b"driver.ps2_kbd0"), usb: up(b"driver.usb_hid0") }
}

impl Found {
    /* What was found, in plain words, a line each. */
    pub fn lines(&self) -> [&'static [u8]; 2] {
        let built_in: &[u8] = if self.built_in {
            b"Built-in keyboard: its controller answered, but no key came from it."
        } else {
            b"Built-in keyboard: none answered."
        };
        let usb: &[u8] = if self.usb {
            b"USB keyboard: the ports are read; no USB keyboard sent a key."
        } else {
            b"USB keyboard: the USB ports are not read."
        };
        [built_in, usb]
    }
}
