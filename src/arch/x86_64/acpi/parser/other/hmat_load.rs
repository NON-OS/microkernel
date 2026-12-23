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

//! HMAT read once at boot through the one decoder (`hmat_entry`), and kept
//! for the broker's NUMA queries, as SLIT's matrix is.

use super::super::state::TableRegistry;
use super::hmat_entry::{structures, Hmat};
use super::hmat_query::{query, HmatValue};
use super::raw_table::bytes;
use spin::RwLock;

static HMAT: RwLock<Option<Hmat>> = RwLock::new(None);

pub fn parse_hmat(registry: &mut TableRegistry) {
    let Some(table) = bytes(registry, b"HMAT") else { return };
    *HMAT.write() = Some(structures(table));
}

/// A latency or bandwidth from initiator to target domain.
pub fn hmat_value(hierarchy: u8, data_type: u8, initiator: u32, target: u32) -> Option<HmatValue> {
    query(&HMAT.read().as_ref()?.matrices, hierarchy, data_type, initiator, target)
}
