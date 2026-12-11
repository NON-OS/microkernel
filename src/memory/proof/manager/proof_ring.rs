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

//! How many memory proofs are kept (NKA-2026-090). Every interrupt-route
//! write recorded one and nothing removed any, so a driver binding and
//! unbinding one INTx line in a loop grew the map in the kernel heap without
//! end. They are kept now as the audit log is, a ring of the most recent:
//! the oldest goes once there are PROOFS_MAX. Pure, so kernel_proofs holds
//! it.

extern crate alloc;

use alloc::collections::BTreeMap;

/// Proofs kept, as the audit log keeps 10000 entries.
pub(crate) const PROOFS_MAX: usize = 10_000;

/// Drop the oldest entries (lowest ids) until `map` holds at most `max`.
pub(crate) fn keep_newest<V>(map: &mut BTreeMap<u64, V>, max: usize) {
    while map.len() > max {
        map.pop_first();
    }
}
