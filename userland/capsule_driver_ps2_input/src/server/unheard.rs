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

//! Whether the interrupt of the controller is heard at all. Some laptops
//! describe the keyboard line in the ACPI entry of the keyboard alone, with
//! another polarity than the ISA one, and sensed the ISA way it stays silent:
//! the bytes come and no interrupt says so. The ports are then read by polling,
//! until an interrupt does come.

/// Passes in a row that found bytes with no interrupt. One that raced its
/// interrupt is followed by a pass that sees it.
const SILENT: u8 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unheard(u8);

impl Unheard {
    /// A pass over the ports read `bytes`; `fired`, an interrupt came first.
    pub fn pass(&mut self, bytes: u32, fired: bool) {
        if fired {
            self.0 = 0;
        } else if bytes > 0 {
            self.0 = self.0.saturating_add(1).min(SILENT);
        }
    }

    pub fn silent(&self) -> bool {
        self.0 == SILENT
    }
}
