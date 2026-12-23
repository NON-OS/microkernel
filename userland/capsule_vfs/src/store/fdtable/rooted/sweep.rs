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

//! The sweep of a full rooted pool: the links of every ended maker go, as
//! the reaper drops them (server/reap.rs). It keeps a clock of its own:
//! the reaper runs before every request, so a sweep on its clock would
//! never run when a make finds the pool full.

use alloc::collections::BTreeMap;

use super::super::liveness::{pid_alive, uptime_ms};
use super::super::types::Store;

/// The least time between two reaps, and between two sweeps.
pub const REAP_GAP_MS: i64 = 2_000;

impl Store {
    /// Drop the links of every maker that has ended, asking the kernel once
    /// for each distinct maker, at most once each `REAP_GAP_MS`. A link of
    /// a live maker never goes, so a full pool of live runs stays full.
    pub fn sweep_links(&mut self) {
        let now = uptime_ms();
        // A clock read before the last sweep counts as due: a sweep drops
        // only what has ended, so an early one costs asks and nothing else.
        let gap = |last: i64| now.checked_sub(last).filter(|g| (0..REAP_GAP_MS).contains(g));
        if self.link_swept.and_then(gap).is_some() {
            return;
        }
        self.link_swept = Some(now);
        let mut asked: BTreeMap<u32, bool> = BTreeMap::new();
        self.links.retain(|_, l| *asked.entry(l.owner).or_insert_with(|| pid_alive(l.owner)));
    }
}
