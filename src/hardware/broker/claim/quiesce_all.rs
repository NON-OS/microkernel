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

//! `quiesce_all`: stops bus mastering on every claimed device for the
//! shutdown wipe, waiting for no lock another CPU may never let go of.

use super::state::CLAIMS;

/// Stop every claimed device from mastering the bus, for the shutdown wipe:
/// a device still writing would put bytes back behind it. The claim table and
/// each table a stop reads are taken as `smp::lock_to_stop` takes them, and
/// nothing is allocated, since a stopped CPU may hold the heap; the claims
/// are left in place. The number of devices stopped, or `None` if a table
/// stayed held, so that some device may still run.
pub fn quiesce_all() -> Option<usize> {
    let missed = crate::smp::missed_locks();
    let claims = crate::smp::lock_to_stop(&CLAIMS)?;
    claims.iter().for_each(|c| super::quiesce::stop_bus_master_quietly(c.device_id));
    (crate::smp::missed_locks() == missed).then_some(claims.len())
}
