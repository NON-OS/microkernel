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

//! Where the register window is mapped, and how long it is.

use super::broker_handles::BrokerHandles;

impl BrokerHandles {
    pub(crate) const fn mmio_user_va(&self) -> u64 {
        self.mmio_user_va
    }

    /// The bytes mapped from `mmio_user_va`: the BAR's, or fewer when an
    /// MSI-X table in the BAR cut the mapping short.
    pub(crate) const fn mmio_len(&self) -> u64 {
        self.mmio_len
    }
}
