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

//! LPIT read once at boot through the one decoder (`lpit_entry`) and kept
//! for the ACPI capsule's suspend-to-idle; `lpit_counter` reads each
//! state's residency counter on request.

use super::super::state::TableRegistry;
use super::lpit_entry::{states, LpiState};
use super::raw_table::bytes;
use alloc::vec::Vec;
use spin::RwLock;

static LPIT: RwLock<Vec<LpiState>> = RwLock::new(Vec::new());

pub fn parse_lpit(registry: &mut TableRegistry) {
    let Some(table) = bytes(registry, b"LPIT") else { return };
    *LPIT.write() = states(table);
}

/// The `index`th low-power idle state.
pub fn lpit_state(index: usize) -> Option<LpiState> {
    LPIT.read().get(index).copied()
}
