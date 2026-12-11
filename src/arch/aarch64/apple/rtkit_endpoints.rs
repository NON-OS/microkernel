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

//! The endpoints a coprocessor announces in RTKit endpoint map
//! (rtkit.rs, `Mgmt::EpMap`): 256 at most, in eight pages of 32. Pure, as
//! rtkit.rs.

/// The endpoints the coprocessor announced, 256 at most (base 0..=7 of 32).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Endpoints([u32; 8]);

impl Endpoints {
    pub fn add(&mut self, base: u8, bitmap: u32) {
        if let Some(word) = self.0.get_mut(usize::from(base)) {
            *word |= bitmap;
        }
    }

    pub fn has(&self, endpoint: u8) -> bool {
        self.0[usize::from(endpoint / 32)] & (1 << (endpoint % 32)) != 0
    }

    /// Every announced endpoint, in order.
    pub fn iter(&self) -> impl Iterator<Item = u8> + '_ {
        (0..=255u8).filter(|&e| self.has(e))
    }
}
