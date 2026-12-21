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
//! Whether a pid binds as the parent of a broker load, given the call of it
//! the broker serves (rule 4). With `nonos-staged-load` the parent must also
//! be live, not torn down and started by the time the call was queued
//! (`parent_rule.rs`, C2 of the fourth review); without it the rule is that
//! of main: the pid names a process and the call is served.

#[cfg(feature = "nonos-staged-load")]
use core::sync::atomic::Ordering;

#[cfg(feature = "nonos-staged-load")]
use crate::process::ProcessState;

/// Whether `raw` binds, `queued` the time the served call of it was queued.
#[cfg(feature = "nonos-staged-load")]
pub(super) fn binds(raw: u32, queued: Option<u64>) -> bool {
    let named = crate::process::get_process(raw).map(|p| super::parent_rule::Named {
        live: !matches!(*p.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_)),
        torn_down: p.teardown_claimed.load(Ordering::Acquire),
        started_ms: p.start_time_ms.load(Ordering::Acquire),
    });
    super::parent_rule::binds(named, queued)
}

/// Whether `raw` binds: it names a process and its call is served.
#[cfg(not(feature = "nonos-staged-load"))]
pub(super) fn binds(raw: u32, queued: Option<u64>) -> bool {
    crate::process::get_process(raw).is_some() && queued.is_some()
}
