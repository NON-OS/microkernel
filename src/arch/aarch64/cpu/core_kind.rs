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

//! The kind of this CPU for the scheduler, on an Apple part that mixes them.

use super::id::{implementer, mpidr_affinity};
use crate::arch::aarch64::apple::core_type::{core_type, CoreType};
use crate::arch::aarch64::boot::multicore::roster;
use crate::smp::topology::CoreKind;

/// Read on the CPU it is about, once the roster is latched.
pub(crate) fn own_core_kind() -> Option<CoreKind> {
    let cores = (0..roster::len()).filter_map(roster::affinity_of);
    core_type(implementer(), mpidr_affinity(), cores).map(|kind| match kind {
        CoreType::Performance => CoreKind::Performance,
        CoreType::Middle => CoreKind::Unknown,
        CoreType::Efficiency => CoreKind::Efficiency,
    })
}
