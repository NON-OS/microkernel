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

//! IPIs over the fast IPI, which carries no number: the sender publishes the
//! line in the pending word of the target first, as Linux does, and the target
//! serves the lowest waiting line.

use core::sync::atomic::{AtomicU32, Ordering};

use crate::arch::aarch64::apple::fast_ipi::fast_ipi;
use crate::arch::aarch64::apple::sysregs;
use crate::arch::aarch64::boot::multicore::{is_left_out, roster};
use crate::arch::aarch64::boot::stack::MAX_CPUS;
use crate::arch::aarch64::cpu::{cpu_id, mpidr_affinity};

// The IPIs of each CPU waiting to be served, one bit per IPI line. Set by the
// sender before its fast IPI, cleared by the target as it serves each.
static PENDING: [AtomicU32; MAX_CPUS] = [const { AtomicU32::new(0) }; MAX_CPUS];

/// The lowest IPI waiting on this CPU. With more behind it, the CPU sends
/// itself a fast IPI, since its own was cleared before this read.
pub(super) fn take_ipi() -> Option<u32> {
    let pending = &PENDING[cpu_id()];
    let waiting = pending.load(Ordering::Acquire);
    if waiting == 0 {
        return None;
    }
    let bit = waiting & waiting.wrapping_neg();
    let before = pending.fetch_and(!bit, Ordering::AcqRel);
    if before & !bit != 0 {
        let own = mpidr_affinity();
        sysregs::send_fast_ipi(fast_ipi(own, own, true));
    }
    Some(bit.trailing_zeros())
}

/// Leave IPI line `line` for the CPU at `index` of the roster and raise a fast
/// IPI on it. Nothing for a place the roster does not have.
pub(super) fn raise(index: usize, line: u32) {
    let Some(mpidr) = roster::affinity_of(index) else { return };
    PENDING[index].fetch_or(1 << line, Ordering::Release);
    sysregs::send_fast_ipi(fast_ipi(mpidr_affinity(), mpidr, true));
}

/// Raise IPI line `line` on the CPU with packed affinity `target`
/// (`cpu::pack_affinity`, what `local_id` returns).
pub(in super::super) fn send_ipi(target: u32, line: u32) -> Result<(), ()> {
    if line >= 16 {
        return Err(());
    }
    let mpidr = u64::from(target & 0x00ff_ffff) | (u64::from(target >> 24) << 32);
    let index = roster::index_of(mpidr).ok_or(())?;
    PENDING[index].fetch_or(1 << line, Ordering::Release);
    sysregs::send_fast_ipi(fast_ipi(mpidr_affinity(), mpidr, true));
    Ok(())
}

pub(in super::super) fn broadcast_ipi(line: u32) -> Result<(), ()> {
    if line >= 16 {
        return Err(());
    }
    let me = cpu_id();
    // A CPU left out is off or parked for good: nothing is sent to it.
    for index in (0..roster::len()).filter(|&i| i != me && !is_left_out(i)) {
        raise(index, line);
    }
    Ok(())
}
