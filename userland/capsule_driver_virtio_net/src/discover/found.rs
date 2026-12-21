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

//! A device as discovery found it: its ID, the BAR its registers sit
//! behind with that BAR's kind and size, and every BAR it has.

use nonos_virtio::Bars;

#[derive(Clone, Copy)]
pub struct Found {
    pub device_id: u64,
    pub register_bar: u8,
    pub register_kind: u8,
    pub register_size: u64,
    /// Every BAR, for the transport choice and the capability checks.
    pub bars: Bars,
}
