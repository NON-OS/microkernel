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

//! Per-process tick counts in 256 pid-hashed slots: `charge_tick`,
//! `ticks_for`, `claim` and `clear`. Each slot answers to the one id that
//! claimed it (accounting/owner.rs).

use core::sync::atomic::{AtomicU64, Ordering};

use crate::process::accounting::Owners;

pub const PROC_TICK_SLOTS: usize = 256;

static PROC_TICKS: [AtomicU64; PROC_TICK_SLOTS] = [const { AtomicU64::new(0) }; PROC_TICK_SLOTS];
static OWNERS: Owners<PROC_TICK_SLOTS> = Owners::empty();

fn ticks(pid: u32) -> &'static AtomicU64 {
    &PROC_TICKS[Owners::<PROC_TICK_SLOTS>::slot(pid)]
}

pub fn charge_tick(pid: u32) {
    if OWNERS.holds(pid) {
        ticks(pid).fetch_add(1, Ordering::Relaxed);
    }
}

/// The ticks of `pid`, or 0 when it does not hold its slot, asked again
/// after the read as `accounting::snapshot` does.
pub fn ticks_for(pid: u32) -> u64 {
    if !OWNERS.holds(pid) {
        return 0;
    }
    let n = ticks(pid).load(Ordering::Relaxed);
    if OWNERS.still_holds(pid) {
        n
    } else {
        0
    }
}

/// Give `pid` its slot from zero when it is handed out.
pub fn claim(pid: u32, taken: impl Fn(u32) -> bool) {
    OWNERS.claim(pid, taken, || ticks(pid).store(0, Ordering::Relaxed));
}

pub fn clear(pid: u32) {
    OWNERS.release(pid, || ticks(pid).store(0, Ordering::Relaxed));
}
