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

use super::state::Palette;

impl Palette {
    /// Append a byte and reset the selection. Return false at the query limit.
    pub fn push(&mut self, byte: u8) -> bool {
        let Some(slot) = self.query.get_mut(self.qlen) else {
            return false;
        };
        *slot = byte;
        self.qlen += 1;
        self.sel = 0;
        true
    }

    /// Remove the final byte and reset the selection. Return false when empty.
    pub fn backspace(&mut self) -> bool {
        let Some(len) = self.qlen.checked_sub(1) else {
            return false;
        };
        self.qlen = len;
        self.sel = 0;
        true
    }
}
