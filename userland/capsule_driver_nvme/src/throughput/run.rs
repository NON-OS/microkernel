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

//! The run: before the server takes its first request, read the plan one
//! command at a time through `read_into`, the path a read request takes,
//! copy out of the queue buffer included. It reads and never writes, so it
//! runs on a disk that holds a system.

use alloc::vec;

use super::plan::{Plan, RUN_MS};
use super::say;
use crate::clock;
use crate::setup::Driver;

pub fn run(driver: &mut Driver) {
    let regs = driver.device.regs;
    let Some(io) = driver.io.as_mut() else { return say::no_queue() };
    let lba_size = io.lba_size;
    let Some(plan) = Plan::new(io.capacity_sectors, lba_size, io.max_sectors()) else {
        return say::no_queue();
    };
    let mut buf = vec![0u8; plan.command_bytes(lba_size) as usize];
    let Some(begun) = clock::uptime_ms() else { return say::no_clock() };
    let budget = clock::budget(RUN_MS);
    let mut done = 0u64;
    while done < plan.commands && !budget.spent(clock::uptime_ms()) {
        if let Err(e) = io.read_into(regs, plan.lba(done), plan.sectors, &mut buf) {
            return say::failed(done, e);
        }
        done += 1;
    }
    let Some(ended) = clock::uptime_ms() else { return say::no_clock() };
    say::read(done * plan.command_bytes(lba_size), ended.saturating_sub(begun), &plan, lba_size);
}
