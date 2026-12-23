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

//! The census itself: every live process, admitted or named for why not.

use super::super::firmware::is_firmware;
use super::counts::Census;
use super::marks::{Admitted, Outside, Proc, AUTHORITY_PUBLISHER, CAP_NETWORK, STARTING_MS};

const STATE_NEW: u8 = 0;

const STATE_ZOMBIE: u8 = 5;

/// The kernel makes init first, so the name counts on no other pid.
const INIT: (u32, &[u8]) = (1, b"init");

pub fn census(procs: &[Proc<'_>], admitted: &[Admitted]) -> Census {
    let mut c = Census::default();
    for p in procs {
        if !runs(p) {
            continue;
        }
        c.running += 1;
        // The firmware entry shares pid 0 with no program; it admits nothing.
        if let Some(a) = admitted.iter().find(|a| a.pid == p.pid && !is_firmware(a.pid)) {
            c.admitted += 1;
            c.grown += u32::from(grew(a.caps, p.caps));
            match a.authority {
                0 => c.vendor += 1,
                AUTHORITY_PUBLISHER => c.signed_only += 1,
                _ => c.enrolled += 1,
            }
            if a.caps & CAP_NETWORK != 0 {
                c.network += 1;
            }
            continue;
        }
        match outside(p) {
            Outside::Init => c.kernel += 1,
            Outside::Guest => c.sandboxed += 1,
            Outside::Starting => c.starting += 1,
            Outside::Unadmitted => {
                c.unadmitted += 1;
                c.first_unadmitted.get_or_insert(p.pid);
            }
        }
    }
    c
}

/// Whether a program holds a capability now that it was not admitted with.
/// Fewer is no concern: a program may drop what it does not need.
pub const fn grew(admitted: u64, now: u64) -> bool {
    now & !admitted != 0
}

/// Whether the row `pid` is a thread and no program of its own: its group is
/// led by another process of the table, `leader`, and it holds nothing that
/// one does not. The kernel files a program under its leader alone.
pub fn is_thread(pid: u32, caps: u64, leader: Option<(u32, u64)>) -> bool {
    leader.is_some_and(|(of, held)| of != pid && !grew(held, caps))
}

/// Why a live process with no registry entry has none.
pub fn outside(p: &Proc<'_>) -> Outside {
    if (p.pid, p.name) == INIT {
        Outside::Init
    } else if p.caps == 0 {
        Outside::Guest
    } else if p.uptime_ms < STARTING_MS {
        Outside::Starting
    } else {
        Outside::Unadmitted
    }
}

/// Whether a table row is a program that runs: created whole, not exited.
pub fn runs(p: &Proc<'_>) -> bool {
    p.state != STATE_NEW && p.state != STATE_ZOMBIE
}
