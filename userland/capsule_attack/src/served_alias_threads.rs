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

//! The two threads of served-alias (served_alias.rs). The alias: a thread
//! whose tid is the pid of the installer modulo 1 024, found by starting
//! threads one by one, which calls test.attack with a wait so short that
//! each call gives up, then takes the late answer from its own inbox: a
//! dequeue the kernel records under that tid. The asker: a thread that
//! asks the installer for its installed list, again and again.

use core::sync::atomic::{AtomicU64, AtomicU8, Ordering};

use nonos_libc::thread::WorkerSeat;
use nonos_libc::{ipc_call, ipc_recv, mk_uptime_ms, mk_yield};

use crate::reply_take::OWN_PORT;

/// A pid modulo this lands on the slot of the pid in a table of this size.
pub const SLOTS: u32 = 1024;
/// How many threads are started at most to find the alias.
const TRIES: u32 = 4 * SLOTS;
const ETIMEDOUT: i64 = -110;
/// OP_LIST_INSTALLED (userland/capsule_installer/src/protocol/types.rs).
const OP_LIST_INSTALLED: u16 = 5;
const ASK_MS: u64 = 5_000;

static ALIAS: WorkerSeat = WorkerSeat::new();
static ASKER: WorkerSeat = WorkerSeat::new();
/// 0 while the started thread waits, 1 when it is the alias, 2 to end it.
static GO: AtomicU8 = AtomicU8::new(0);
/// The uptime at which both threads stop.
pub static UNTIL: AtomicU64 = AtomicU64::new(0);
pub static DEQUEUED: AtomicU64 = AtomicU64::new(0);
pub static ANSWERED: AtomicU64 = AtomicU64::new(0);
pub static LOST: AtomicU64 = AtomicU64::new(0);
pub static OTHER: AtomicU64 = AtomicU64::new(0);

fn running() -> bool {
    (mk_uptime_ms() as u64) < UNTIL.load(Ordering::Acquire)
}

fn alias_job(_: usize) {
    loop {
        match GO.load(Ordering::Acquire) {
            0 => {
                let _ = mk_yield();
            }
            1 => break,
            _ => return,
        }
    }
    while running() {
        let mut back = [0u8; 8];
        let _ = ipc_call(OWN_PORT, b"L", &mut back, 1);
        let mut late = [0u8; 8];
        if ipc_recv(0, &mut late, 20) > 0 {
            DEQUEUED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Start threads until one has a tid that is `installer` modulo SLOTS
/// and is not it, and let that one run: its tid, or None.
pub fn start_alias(installer: u32) -> Option<u32> {
    for _ in 0..TRIES {
        GO.store(0, Ordering::Release);
        let tid = ALIAS.spawn(alias_job, 0).ok()?;
        if tid % SLOTS == installer % SLOTS && tid != installer {
            GO.store(1, Ordering::Release);
            return Some(tid);
        }
        GO.store(2, Ordering::Release);
        while ALIAS.busy() {
            let _ = mk_yield();
        }
    }
    None
}

fn asker_job(port: usize) {
    let mut seq = 0u32;
    while running() {
        seq = seq.wrapping_add(1);
        let mut req = [0u8; 8];
        req[..4].copy_from_slice(&seq.to_le_bytes());
        req[4..6].copy_from_slice(&OP_LIST_INSTALLED.to_le_bytes());
        let mut back = [0u8; 1024];
        let rc = ipc_call(port as u64, &req, &mut back, ASK_MS);
        let count = match rc {
            ETIMEDOUT => &LOST,
            rc if rc > 0 => &ANSWERED,
            _ => &OTHER,
        };
        count.fetch_add(1, Ordering::Relaxed);
    }
}

/// Start the asker on `port`, that of the installer; false if no thread started.
pub fn start_asker(port: u32) -> bool {
    ASKER.spawn(asker_job, port as usize).is_ok()
}

/// Wait for both threads to end.
pub fn join() {
    while ALIAS.busy() || ASKER.busy() {
        let _ = mk_yield();
    }
}
