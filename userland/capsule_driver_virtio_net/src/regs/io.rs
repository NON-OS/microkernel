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

//! How the registers are reached: a memory window or an I/O port grant.

use nonos_virtio::Mmio;

/// The legacy window in a memory BAR (every access bounds checked against
/// the mapping) or an I/O BAR (every access a broker call on the grant).
#[derive(Clone, Copy)]
pub(super) enum RegIo {
    Mmio(Mmio),
    Pio(u64),
}
