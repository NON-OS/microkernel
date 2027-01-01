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

//! Apple DART, t8110: the IOMMU in front of each DMA master on the M5
//! (docs/apple/m5-map.md, A-DART), the layout of Linux driver
//! (drivers/iommu/apple-dart.c, io-pgtable-dart.c). Every stream
//! translates; none is put in bypass.

pub mod backend;
mod described;
pub mod geometry;
pub mod left;
pub mod pte;
pub mod refused;
pub mod regs;
pub mod set;
mod set_domain;
mod set_domains;
mod set_map;
mod set_off;
mod set_unit;
pub mod table;
mod table_free;
pub mod table_types;
pub mod unit;
pub mod unit_fault;
pub mod unit_types;
pub mod was;
pub mod window;

pub use described::{describe, described};
