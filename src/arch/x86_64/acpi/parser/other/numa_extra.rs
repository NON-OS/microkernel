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

//! The NUMA facts beyond the processors' domains and the memory ranges:
//! SLIT's distances and SRAT's Generic Initiators, the devices that start
//! memory accesses from a domain of their own. Kept here, as IVRS's units
//! are, for the broker's device queries.

use super::super::state::TableRegistry;
use super::raw_table::bytes;
use super::slit_matrix::matrix;
use super::srat_entry::Handle;
use alloc::vec::Vec;
use spin::RwLock;

static DISTANCES: RwLock<Option<(usize, Vec<u8>)>> = RwLock::new(None);
static INITIATORS: RwLock<Vec<(u32, Handle)>> = RwLock::new(Vec::new());

pub(super) fn add_initiator(domain: u32, handle: Handle) {
    INITIATORS.write().push((domain, handle));
}

pub fn parse_slit(registry: &mut TableRegistry) {
    let Some(table) = bytes(registry, b"SLIT") else { return };
    *DISTANCES.write() = matrix(table);
}

/// Whether a SLIT gave a distance matrix that reads.
pub(super) fn has_distances() -> bool {
    DISTANCES.read().is_some()
}

/// SLIT's distance between two localities (proximity domains).
pub fn numa_distance(from: u32, to: u32) -> Option<u8> {
    let d = DISTANCES.read();
    let (n, m) = d.as_ref()?;
    let (from, to) = (usize::try_from(from).ok()?, usize::try_from(to).ok()?);
    (from < *n && to < *n).then(|| m[from * n + to])
}

pub fn numa_initiators() -> Vec<(u32, Handle)> {
    INITIATORS.read().clone()
}
