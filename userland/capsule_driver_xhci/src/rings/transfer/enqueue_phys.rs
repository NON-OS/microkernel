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

//! Where the next TRB on a transfer ring will be written.

use super::state::TransferRing;
use crate::constants::TRB_BYTES;
impl TransferRing {
    /// Where the next TRB will be written.
    pub fn enqueue_phys(&self) -> u64 {
        self.region.phys() + (self.enqueue_index as u64) * (TRB_BYTES as u64)
    }
}
