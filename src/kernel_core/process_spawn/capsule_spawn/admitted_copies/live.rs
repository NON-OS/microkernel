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

//! Copies of one admitted program alive now, counted afresh from the process
//! table as the spawn bounds count children (child_limits.rs), so nothing is
//! held to leak: a copy that ends stops counting the moment the table says
//! so. A copy is a process under the reserved `copy.` label, attested under
//! the measurement of that program; the original is not one.

use crate::process::{ProcessState, PROCESS_TABLE};

/// The label every copy is created under (from_vfs/load/copy_child.rs).
pub(crate) const COPY_PREFIX: &str = "copy.";

pub(crate) fn live_copies(measured: &[u8; 32]) -> usize {
    let mut n = 0;
    for p in PROCESS_TABLE.get_all_processes() {
        let leader = p.tgid.load(core::sync::atomic::Ordering::Relaxed) == p.pid;
        let ended =
            matches!(*p.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_));
        let copy = p.name.lock().starts_with(COPY_PREFIX);
        if !leader || ended || !copy {
            continue;
        }
        let attested = crate::security::attest_registry::attested_of(p.pid);
        if attested.is_some_and(|a| &a.measurement == measured) {
            n += 1;
        }
    }
    n
}
