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

//! One finger of a report: 30 bytes, every number little-endian.
//!
//! The fields, their offsets and what each means: AsahiLinux/linux at
//! 8488d50bbc52, drivers/hid/hid-magicmouse.c, struct tp_finger. The
//! 16-bit fields are read as signed, as its le16_to_int does. Bytes 3
//! (unknown), 22 to 25 (zeros) and 28 to 29 (varies) are not kept.

/// Bytes one finger takes.
pub const FINGER_LEN: usize = 30;

/// States from the finger landing to it lifting: the same file, enum
/// tp_hover_state, TP_HOVER_TOUCH_DOWN and TP_HOVER_LIFTING. Below them the
/// finger is not there or hovers, above them it has gone.
const TOUCH_DOWN: u8 = 3;
const LIFTING: u8 = 5;
/// A flat thumb, as the same file says of contact_type.
const THUMB: u8 = 1;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Finger {
    /// The contact, the same value for as long as it lasts.
    pub id: u8,
    pub state: u8,
    /// What the firmware of the pad takes the contact for: 0 not known yet, 1 a
    /// flat thumb, 2 to 5 fingertips, 7 a palm.
    pub kind: u8,
    pub x: i16,
    /// Grows away from the user, the other way from a HID touchpad.
    pub y: i16,
    pub rel_x: i16,
    pub rel_y: i16,
    pub tool_major: i16,
    pub tool_minor: i16,
    /// 16384 for a point, else an angle of 15 bits.
    pub orientation: i16,
    pub touch_major: i16,
    pub touch_minor: i16,
    pub pressure: i16,
}

impl Finger {
    pub(super) fn read(b: &[u8; FINGER_LEN]) -> Self {
        let at = |low: u8, high: u8| i16::from_le_bytes([low, high]);
        Self {
            id: b[0],
            state: b[1],
            kind: b[2],
            x: at(b[4], b[5]),
            y: at(b[6], b[7]),
            rel_x: at(b[8], b[9]),
            rel_y: at(b[10], b[11]),
            tool_major: at(b[12], b[13]),
            tool_minor: at(b[14], b[15]),
            orientation: at(b[16], b[17]),
            touch_major: at(b[18], b[19]),
            touch_minor: at(b[20], b[21]),
            pressure: at(b[26], b[27]),
        }
    }

    /// The finger touches the pad. The same file, magicmouse_raw_event_mtp:
    /// a contact of no touch size, or in a state outside landing to lifting,
    /// is passed over.
    pub fn down(&self) -> bool {
        self.touch_major != 0 && (TOUCH_DOWN..=LIFTING).contains(&self.state)
    }

    /// The firmware of the pad takes it for a thumb lying on the pad.
    pub(super) fn thumb(&self) -> bool {
        self.kind == THUMB
    }
}
