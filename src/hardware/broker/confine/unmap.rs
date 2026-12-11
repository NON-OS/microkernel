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

//! A grant taken back out of the domain of its capsule.

use super::iova;
use super::table::CAPSULES;

/// True once no device can reach the grant, which is when its frames may be
/// scrubbed and handed to someone else. False means they must not be.
pub(in crate::hardware::broker) fn unmap(pid: u32, iova: u64, length: u64, confined: bool) -> bool {
    if !confined {
        return true;
    }
    let mut all = CAPSULES.lock();
    let Some(c) = all.iter_mut().find(|c| c.pid == pid) else {
        // The last device of the capsule was detached, which denied it this too.
        return true;
    };
    if c.domain.unmap(iova, length as usize).is_err() {
        return false;
    }
    iova::give_back(c, iova, length);
    true
}

/// As `unmap`, for a run a device may still write: the mapping goes, the
/// invalidation waited on, so a late write faults; the run is not given
/// back, so no later mapping lies under that write. It returns to use only
/// with the domain of the capsule, when the driver restarts.
pub(in crate::hardware::broker) fn unmap_held(pid: u32, iova: u64, length: u64) -> bool {
    let mut all = CAPSULES.lock();
    let Some(c) = all.iter_mut().find(|c| c.pid == pid) else {
        return true;
    };
    let out = c.domain.unmap(iova, length as usize).is_ok();
    c.held = c.held.saturating_add(length);
    out
}

/// Bytes of IOVA `pid` domain holds from reads its driver did not answer.
pub(in crate::hardware::broker) fn held_bytes(pid: u32) -> u64 {
    CAPSULES.lock().iter().find(|c| c.pid == pid).map_or(0, |c| c.held)
}
