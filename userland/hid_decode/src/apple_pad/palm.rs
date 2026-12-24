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

//! Whether a contact is a palm, from that contact alone.
//!
//! The firmware of the pad says so itself for some: kind 7 is a palm in
//! AsahiLinux/linux at 8488d50bbc52, drivers/hid/hid-magicmouse.c,
//! TP_CONTACT_TYPE_PALM. The rest go by size, as libinput does it for the
//! pads behind MTP: at 030755f59ad3, quirks/50-system-apple.quirks gives them
//! AttrPalmSizeThreshold=1600, and src/evdev-mt-touchpad.c takes a touch
//! past it on either axis for a palm. The driver above doubles both axes
//! before libinput reads them, so here the bound is half of it. It was set
//! on earlier laptops and has NOT BEEN MEASURED on the M5.

use super::finger::Finger;

const FIRMWARE_PALM: u8 = 7;
const LONGEST_FINGER: i16 = 800;

pub(super) fn is_palm(f: &Finger) -> bool {
    f.kind == FIRMWARE_PALM || f.touch_major.max(f.touch_minor) > LONGEST_FINGER
}
