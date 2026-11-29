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

//! The attack capsule's gates: each attempt the kernel answers by ending the
//! caller (a call outside its signed manifest, src/syscall/contract/
//! dispatch.rs) is made by a process of its own, spawned with argv "gate <n>"
//! (userland/capsule_attack/src/gate.rs). One at a time, each to its end, so
//! the next takes the capsule's names once teardown has released them. The
//! capsule says when there is no gate n by its exit status, so the list is
//! kept in the capsule alone.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec;

use crate::process::core::PROCESS_TABLE;
use crate::sys::boot_log;

/// userland/capsule_attack/src/gate.rs NO_SUCH_GATE.
const NO_SUCH_GATE: i32 = 64;

/// More than the capsule has, so a capsule that never says "no such gate"
/// still ends the loop.
const MAX_GATES: u32 = 64;

/// How long one gate may take to be ended. Its whole life is one line and
/// one call; one that is still running after this is the failure itself, and
/// the checker reports the gates after it as never attempted.
const GATE_DEADLINE_MS: u64 = 20_000;

/// The least time from one gate's spawn to the next. The serial line echoes
/// at most 8 lines a second of one tag (src/log/backend/serial_budget.rs
/// PER_SECOND) and counts the rest, and the checker needs every gate's
/// [CAP-KILL] on the line: gates back to back lost five of them to the
/// budget. Spaced so, at most four fall in any one second.
const GATE_SPACING_MS: u64 = 250;

pub(super) fn run() {
    let mut n = 0;
    while n < MAX_GATES {
        let started = crate::time::timestamp_millis();
        let argv = vec![String::from("gate"), format!("{}", n)];
        let pid = match super::spawn::spawn(Some(argv)) {
            Ok(pid) => pid,
            Err(_) => {
                boot_log::error("SELFTEST attack gate spawn failed");
                return;
            }
        };
        match ended(pid) {
            Some(NO_SUCH_GATE) => return,
            Some(_) => wait_until(started.saturating_add(GATE_SPACING_MS)),
            None => {
                let mut l = crate::sys::serial::Line::new();
                l.str(b"[ATTACK-NOTE] gate ")
                    .str(format!("{} (pid {})", n, pid).as_bytes())
                    .str(b" was still running after its deadline; the gates after it were not tried")
                    .end();
                return;
            }
        }
        n += 1;
    }
}

fn wait_until(at_ms: u64) {
    while crate::time::timestamp_millis() < at_ms {
        crate::sched::yield_now();
    }
}

/// `pid`'s exit status once its teardown is finished, or None at the
/// deadline. Not its zombie state and not its reap log entry: the reply
/// endpoint and inbox are released by name at the exit and again when its
/// tables are freed a tick later (src/process/exit/finalize.rs), and a gate
/// spawned in that gap had its reply inbox taken by the last one's second
/// release, so every call it made failed ENOENT. The process leaves the
/// table as the last step of that second release.
fn ended(pid: u32) -> Option<i32> {
    let deadline = crate::time::timestamp_millis().saturating_add(GATE_DEADLINE_MS);
    while crate::time::timestamp_millis() < deadline {
        if PROCESS_TABLE.find_by_pid(pid).is_none() {
            return Some(crate::process::exit::peek_exit_status(pid).unwrap_or(-1));
        }
        crate::sched::yield_now();
    }
    None
}
