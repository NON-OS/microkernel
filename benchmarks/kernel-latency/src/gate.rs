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

//! The cheapest call through the Linux system call entry, beside MkGetPid
//! on NONOS (userland/capsule_spawn_proof/src/latency/gate.rs): getpid, raw,
//! timed a round at a time.

use crate::stats::spread;
use crate::{raw, Clock, ROUNDS};

pub(crate) fn getpid(clock: &Clock) -> Result<(u64, u64), String> {
    let mut ns = Vec::with_capacity(ROUNDS);
    for i in 0..2 * ROUNDS {
        let t0 = clock.now();
        let r = raw::getpid();
        let t1 = clock.now();
        if r <= 0 {
            return Err(format!("getpid returned {r}"));
        }
        if i >= ROUNDS {
            ns.push(clock.ns(t0, t1));
        }
    }
    Ok(spread(&mut ns))
}
