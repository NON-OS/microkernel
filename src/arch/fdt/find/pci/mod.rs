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

//! Device-tree PCI host discovery: the ECAM host, `bus-range`, INTx
//! `interrupt-map` parsing and requester-id maps.

mod bus_range;
mod find;
mod info;
mod intx;
mod intx_entry;
mod intx_parse;
mod ranges;
mod rid_map;

pub use bus_range::bus_range;
pub use find::{find, host};
pub use info::PciHost;
pub use intx::{IntxMap, IntxRoute, MAX_INTX};
pub use intx_parse::interrupt_map;
pub(in crate::arch::fdt::find) use rid_map::rid_map;
