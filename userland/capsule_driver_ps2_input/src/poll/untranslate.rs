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

//! The controller's scan code translation, done here when the controller
//! does not do it. A keyboard sends set 2: a key's code, F0 before the code
//! of its release, E0 and E1 before extended keys. With translation on the
//! controller hands on set 1, the code of the same key with bit 7 set for a
//! release, and the keymap reads set 1 alone. A controller that leaves its
//! translation off (init/enable_keyboard/scan_set.rs finds it by the
//! keyboard's ID) would have every key read as another or as none: Enter,
//! the arrows, Escape and Space as none.

/// The set 2 code of each set 1 code, 0 for none: the table the controller
/// translates by (Linux has it as atkbd_unxlate_table), read backwards to
/// make SET1 below.
const SET2_OF_SET1: [u8; 128] = [
    0, 118, 22, 30, 38, 37, 46, 54, 61, 62, 70, 69, 78, 85, 102, 13, 21, 29, 36, 45, 44, 53, 60,
    67, 68, 77, 84, 91, 90, 20, 28, 27, 35, 43, 52, 51, 59, 66, 75, 76, 82, 14, 18, 93, 26, 34, 33,
    42, 50, 49, 58, 65, 73, 74, 89, 124, 17, 41, 88, 5, 6, 4, 12, 3, 11, 2, 10, 1, 9, 119, 126,
    108, 117, 125, 123, 107, 115, 116, 121, 105, 114, 122, 112, 113, 127, 96, 97, 120, 7, 15, 23,
    31, 39, 47, 55, 63, 71, 79, 86, 94, 8, 16, 24, 32, 40, 48, 56, 64, 87, 111, 19, 25, 57, 81, 83,
    92, 95, 98, 99, 100, 101, 103, 104, 106, 109, 110, 0, 0,
];

/// The set 1 code of each set 2 code below 0x80; 0 for none.
const SET1: [u8; 128] = {
    let mut out = [0u8; 128];
    let mut set1 = 1;
    while set1 < 128 {
        let set2 = SET2_OF_SET1[set1] as usize;
        if set2 != 0 {
            out[set2] = set1 as u8;
        }
        set1 += 1;
    }
    out
};

/// F7 and Alt+SysRq, the set 2 codes past 0x7F the controller translates.
const SET2_F7: u8 = 0x83;
const SET2_SYSRQ: u8 = 0x84;
const SET1_F7: u8 = 0x41;
const SET1_SYSRQ: u8 = 0x54;
const BREAK: u8 = 0xF0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Untranslate {
    /// The controller hands on set 2: translate here.
    pub on: bool,
    /// An F0 came: the next code is a release.
    released: bool,
}

impl Untranslate {
    pub const fn new(on: bool) -> Self {
        Self { on, released: false }
    }

    /// The byte the controller would have handed on for `byte`; None for an
    /// F0, which marks the code after it.
    pub fn take(&mut self, byte: u8) -> Option<u8> {
        if !self.on {
            return Some(byte);
        }
        let set1 = match byte {
            BREAK => {
                self.released = true;
                return None;
            }
            0..=0x7F => SET1[byte as usize],
            SET2_F7 => SET1_F7,
            SET2_SYSRQ => SET1_SYSRQ,
            // Prefixes and replies (E0, E1, FA, FE, AA, EE, ...) pass as the
            // controller passes them.
            _ => return Some(byte),
        };
        let released = core::mem::take(&mut self.released);
        Some(if released { set1 | 0x80 } else { set1 })
    }
}
