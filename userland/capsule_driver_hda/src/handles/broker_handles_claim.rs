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

//! The claim the handles were taken under: device and epoch.

use super::broker_handles::BrokerHandles;

impl BrokerHandles {
    /// The device and the epoch of the claim on it, which every PCI
    /// configuration write names.
    pub(crate) const fn claim(&self) -> (u64, u64) {
        (self.device_id, self.claim_epoch)
    }
}
