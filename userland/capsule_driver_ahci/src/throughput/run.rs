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
//! command at a time through `transfer` and `take`, the path a read request
//! takes, copy out of the port buffer included. It reads and never writes, so
//! it runs on a disk that holds a system.

use alloc::vec;

use nonos_libc::mk_uptime_ms;

use super::plan::{Plan, RUN_MS};
use super::say;
use crate::constants::ata::{MAX_SECTORS, SECTOR_SIZE};
use crate::engine::transfer;
use crate::setup::Driver;

pub fn run(driver: &mut Driver) {
    let regs = driver.regs;
    let Some(port) = driver.block.as_mut() else { return say::no_disk() };
    let lba_size = SECTOR_SIZE as u32;
    let Some(plan) = Plan::new(port.capacity_sectors, lba_size, MAX_SECTORS) else {
        return say::no_disk();
    };
    let mut buf = vec![0u8; plan.command_bytes(lba_size) as usize];
    let Some(begun) = uptime_ms() else { return say::no_clock() };
    let mut done = 0u64;
    while done < plan.commands {
        let Some(now) = uptime_ms() else { return say::no_clock() };
        if now.saturating_sub(begun) >= RUN_MS {
            break;
        }
        let read = transfer(port, regs, plan.lba(done), plan.sectors, false);
        if let Err(e) = read.and_then(|()| port.take(&mut buf)) {
            return say::failed(done, e);
        }
        done += 1;
    }
    let Some(ended) = uptime_ms() else { return say::no_clock() };
    say::read(done * plan.command_bytes(lba_size), ended.saturating_sub(begun), &plan, lba_size);
}

/// The kernel uptime in milliseconds, None when the read fails.
fn uptime_ms() -> Option<u64> {
    u64::try_from(mk_uptime_ms()).ok()
}
