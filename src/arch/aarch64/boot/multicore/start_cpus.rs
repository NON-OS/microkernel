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

//! Starting every secondary CPU in the roster, each on its own kernel stack,
//! then waiting a bounded time for them to check in and reporting the count.

use crate::arch::aarch64::boot::info::BootInfo;
use crate::arch::aarch64::boot::stack::get_kernel_stack;
use crate::arch::aarch64::timer::current_time_ns;
use crate::sys::serial;

use super::state::{online_cpu_count, ROLL};
use super::{left_out, roster, start_one};

/// How long the released CPUs have to check in. A CPU that is there takes far
/// less; one left out stays out, so a busy host under QEMU gets its share too.
const CHECKIN_NS: u64 = 3_000_000_000;

/// Power on every CPU the device tree listed except the one running this.
///
/// A CPU that will not start is reported and left out rather than halting the
/// machine: the boot CPU is enough to run the system, and taking the whole
/// kernel down because one core of many refused to come up turns a degraded
/// boot into no boot at all.
pub fn start_secondary_cpus(boot_info: &BootInfo) {
    crate::arch::aarch64::mmu::publish_for_secondaries();

    for index in 1..roster::len() {
        let Some(affinity) = roster::affinity_of(index) else {
            continue;
        };
        let started = get_kernel_stack(index)
            .ok_or(&b"no stack for it"[..])
            .and_then(|stack_top| start_one::start(boot_info, index, affinity, stack_top));
        if let Err(reason) = started {
            leave_out(index, reason);
        }
    }

    wait_for_checkin();
}

fn wait_for_checkin() {
    let start = current_time_ns();
    for index in 1..roster::len() {
        while !ROLL.is_settled(index) {
            // Past the time, whoever has not answered is left out. One that is
            // checking in just now is not, and has only stores left to make.
            if current_time_ns().saturating_sub(start) >= CHECKIN_NS {
                leave_out(index, b"it did not check in");
            }
            core::hint::spin_loop();
        }
    }
    // Said either way, so a boot where every core came up says so rather than
    // saying nothing, and a boot check can read the count.
    let mut l = serial::Line::new();
    l.str(b"[SMP] online=").dec(u64::from(online_cpu_count()));
    l.str(b" of ").dec(roster::len() as u64);
    l.end();
}

fn leave_out(index: usize, reason: &[u8]) {
    if ROLL.leave_out(index) {
        left_out::say(index, roster::affinity_of(index).unwrap_or(0), reason);
    }
}
