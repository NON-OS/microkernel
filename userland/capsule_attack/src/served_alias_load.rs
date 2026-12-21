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

//! The loader of served-alias (served_alias.rs), for C1 of the fourth
//! review: while the alias dequeues, a thread asks the installer to load
//! `stage_page` four times a second, under the rate of eight. The kernel
//! binds a load of the installer to the request it serves, read beside the
//! queue of its exact pid (rule 4 of the installer page). Under a binding
//! the alias could overwrite, the load of the sender would be refused
//! EPERM, as a shell launch would; every load must pass that check.

use core::sync::atomic::{AtomicU64, Ordering};

use nonos_libc::{mk_uptime_ms, WorkerSeat};

use crate::served_alias_threads::UNTIL;
use crate::stage_mem::pause;
use crate::stage_wire::{self as wire, EINVAL, EPERM, PAGE};

const LOAD_MS: u64 = 5_000;
const EVERY_MS: u64 = 250;

static LOADER: WorkerSeat = WorkerSeat::new();
static PORT: AtomicU64 = AtomicU64::new(0);
/// Loads answered, loads refused EPERM, and loads of a store without
/// `stage_page` (EINVAL).
pub static LOADED: AtomicU64 = AtomicU64::new(0);
pub static REFUSED: AtomicU64 = AtomicU64::new(0);
pub static MISSING: AtomicU64 = AtomicU64::new(0);

fn loader(_: usize) {
    while (mk_uptime_ms() as u64) < UNTIL.load(Ordering::Acquire) {
        let count = match wire::load(PORT.load(Ordering::Acquire), PAGE, b"", LOAD_MS) {
            EPERM => &REFUSED,
            EINVAL => &MISSING,
            _ => &LOADED,
        };
        count.fetch_add(1, Ordering::Relaxed);
        pause(EVERY_MS);
    }
}

/// Start the loader on the installer at `port`; false if no thread started.
pub fn start(port: u32) -> bool {
    PORT.store(u64::from(port), Ordering::Release);
    LOADER.spawn(loader, 0).is_ok()
}

/// Wait for the loader to end; false if it was still there after the
/// reap wait, which outlasts its last load.
pub fn join() -> bool {
    crate::stage_asker::reaped(&LOADER)
}
