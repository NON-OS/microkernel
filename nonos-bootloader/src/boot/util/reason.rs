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

//! What a refusal tells the person and the firmware before the restart. Pure,
//! so the host proofs run this file.

/// How long the reason stays readable, in seconds.
pub const HOLD_S: u32 = 30;
/// The longest reason the firmware is given, its closing NUL included.
pub const REASON_UNITS: usize = 96;

/// The seconds the console holds the reason: none where the refusal screen
/// has shown it for as long, all of them where there was no screen.
pub fn console_hold_s(shown_on_screen: bool) -> u32 {
    if shown_on_screen {
        0
    } else {
        HOLD_S
    }
}

/// The reset data of ResetSystem (UEFI 2.10, 8.5.1): a CHAR16 string that
/// ends in NUL. A reason too long is cut, and what is not ASCII becomes `?`.
pub struct ResetData {
    bytes: [u8; REASON_UNITS * 2],
    len: usize,
}

impl ResetData {
    pub fn new(reason: &str) -> Self {
        let mut bytes = [0u8; REASON_UNITS * 2];
        let mut units = 0;
        for c in reason.chars().take(REASON_UNITS - 1) {
            bytes[units * 2] = if matches!(c, ' '..='~') { c as u8 } else { b'?' };
            units += 1;
        }
        Self { bytes, len: (units + 1) * 2 }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}
