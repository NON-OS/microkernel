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
//! What the reaper waits for before it tries anything: the other stage
//! tests to end, then the installer. init starts the reaper before the
//! desktop services, the installer among them, so neither is there when it
//! starts; a reaper that asked once gave up before the lane could run.

use nonos_libc::{mk_idle_ms, mk_uptime_ms};

use crate::{appear, procs, wire};

/// How long the other stage tests and the installer may take to appear,
/// and the other tests to end.
pub const APPEAR_MS: u64 = 60_000;
const END_MS: u64 = 30 * 60_000;
const POLL_MS: u64 = 500;
const OTHERS: [&[u8]; 2] = [b"attack", b"spawn_proof"];

pub fn now() -> u64 {
    u64::try_from(mk_uptime_ms()).unwrap_or(0)
}

fn idle(ms: u64) {
    let _ = mk_idle_ms(ms);
}

/// True once the other stage tests ran and ended, or never appeared.
pub fn others_done() -> bool {
    let start = now();
    let mut seen = false;
    loop {
        let Some(running) = procs::any_running(&OTHERS) else { return false };
        seen |= running;
        let waited = now().saturating_sub(start);
        if (!running && (seen || waited >= APPEAR_MS)) || waited >= END_MS {
            return !running;
        }
        idle(POLL_MS);
    }
}

/// The port and pid of the installer once it serves, or None after `APPEAR_MS`.
pub fn installer() -> Option<(u64, u32)> {
    appear::within(APPEAR_MS, POLL_MS, now, idle, wire::installer)
}
