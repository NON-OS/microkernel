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

use super::checkin_wait::CheckinWait;
use super::state::{online_cpu_count, ROLL};
use super::{left_out, roster, start_one, stray};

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
    let mut wait = CheckinWait::new(current_time_ns());
    for index in 1..roster::len() {
        // One that is checking in when the time is up has only stores left to
        // make, and gets the same time once more for them.
        let mut joining: Option<CheckinWait> = None;
        while !ROLL.is_settled(index) {
            let now = current_time_ns();
            if wait.is_over(now) && !miss(index) {
                let more = joining.get_or_insert_with(|| CheckinWait::new(now));
                if more.is_over(now) {
                    give_up(index);
                }
            }
            core::hint::spin_loop();
        }
    }
    stray::say();
    // Said either way, so a boot where every core came up says so rather than
    // saying nothing, and a boot check can read the count.
    let mut l = serial::Line::new();
    l.str(b"[SMP] online=").dec(u64::from(online_cpu_count()));
    l.str(b" of ").dec(roster::len() as u64);
    l.end();
}

fn leave_out(index: usize, reason: &[u8]) -> bool {
    let left = ROLL.leave_out(index);
    if left {
        left_out::say(index, roster::affinity_of(index).unwrap_or(0), reason);
    }
    left
}

/// Its time to check in is up, and it is not at it.
fn miss(index: usize) -> bool {
    let missed = leave_out(index, b"it did not check in");
    if missed {
        left_out::say_last_step(index);
    }
    missed
}

/// It may have registered itself already, and would be waited for in every
/// shootdown. Should it come back, it finds itself given up and parks.
fn give_up(index: usize) {
    if ROLL.give_up(index) {
        crate::smp::retire_secondary(index);
        let affinity = roster::affinity_of(index).unwrap_or(0);
        left_out::say(index, affinity, b"it stopped while it checked in");
        left_out::say_last_step(index);
    }
}
