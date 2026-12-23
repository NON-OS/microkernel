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

//! The seed of the kernel in the loader: one copy, on the frame that made it,
//! until it is written into the handoff. It is passed by reference alone, and
//! each buffer it goes through is zero afterwards. Pure, so the host proofs
//! run this file.

use super::util::scrub;

pub struct Seed([u8; 32]);

impl Seed {
    pub const fn empty() -> Self {
        Self([0u8; 32])
    }

    /// Take the first half of a collection, and leave the collection zero.
    pub fn take(&mut self, collected: &mut [u8; 64]) {
        self.0.copy_from_slice(&collected[..32]);
        scrub(collected);
    }

    /// Write the seed where the kernel reads it, and leave this copy zero.
    pub fn hand_over(&mut self, to: &mut [u8; 32]) {
        to.copy_from_slice(&self.0);
        scrub(&mut self.0);
    }

    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|&b| b == 0)
    }
}

impl Drop for Seed {
    fn drop(&mut self) {
        scrub(&mut self.0);
    }
}
