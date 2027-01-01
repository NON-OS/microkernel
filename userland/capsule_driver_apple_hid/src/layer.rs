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

//! What the Fn key makes of others. The keyboard sends each key as what is
//! printed on it, and Fn beside them; what the two mean together is for the
//! host to say. The pairs are those of AsahiLinux/linux at 8488d50bbc52,
//! drivers/hid/hid-apple.c, magic_keyboard_2021_and_2024_fn_keys, the table
//! it takes for a keyboard behind MTP. Only the top-row keys whose picture
//! this system acts on are changed without Fn; the others stay F keys.
//! A key is what it went down as until it comes up, whatever Fn does.

use nonos_hid_decode::{boot_report::BootReport, is_error_code::is_error_code};

/// With Fn held: Backspace and the arrows, as keyboard usages. Enter stays
/// what it is: the keypad Enter a Mac makes of it types the same.
const WITH_FN: [(u8, u8); 5] = [
    (0x2A, 0x4C), // Delete
    (0x52, 0x4B), // Page Up
    (0x51, 0x4E), // Page Down
    (0x50, 0x4A), // Home
    (0x4F, 0x4D), // End
];
/// Without it: F10 to F12 are Mute, Volume Down and Volume Up.
const WITHOUT_FN: [(u8, u8); 3] = [(0x43, 0x7F), (0x44, 0x81), (0x45, 0x80)];

#[derive(Default)]
pub struct Layer {
    /// Each key down, as the keyboard sends it and as it went down.
    down: [(u8, u8); 6],
}

impl Layer {
    /// `report` with every key as it is meant, `function` telling whether Fn
    /// is down.
    pub fn apply(&mut self, mut report: BootReport, function: bool) -> BootReport {
        // Too many keys down: the report names none, and those held stay.
        if report.keys.iter().any(|&k| is_error_code(k)) {
            return report;
        }
        let pairs: &[(u8, u8)] = if function { &WITH_FN } else { &WITHOUT_FN };
        let find = |pairs: &[(u8, u8)], key| pairs.iter().find(|p| p.0 == key).map(|p| p.1);
        let down = report
            .keys
            .map(|key| (key, find(&self.down, key).or_else(|| find(pairs, key)).unwrap_or(key)));
        self.down = down;
        report.keys = down.map(|(_, as_what)| as_what);
        report
    }
}
