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
//! The capability table of a process lives exactly as long as the process. The
//! attack capsule is spawned with argv "life <n>" once for each way a
//! process with eight threads ends (userland/capsule_attack/src/life.rs):
//! 0 its leader exits, which ends the group; 1 a worker faults; 2 it is
//! killed from outside, through the teardown `sys_kill` runs once it has
//! authorized the sender (the capsule may kill only its own children and
//! has none). Each thread is blocked in IPC or spinning when the end comes.
//! For each, one line: the table seen with all nine pids, then closed, and
//! the leader pid one `allocate_tid` may give again.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::capabilities::{held, watch};
use crate::process::core::{pid_taken, PROCESS_TABLE};

const CASES: [&str; 3] = ["exit-group", "worker-fault", "kill"];
/// The leader and its eight threads.
const MEMBERS: usize = 9;
const DEADLINE_MS: u64 = 20_000;
const SIGKILL: i32 = 9;

pub(super) fn run() {
    for (n, name) in CASES.iter().enumerate() {
        let argv = vec![String::from("life"), format!("{}", n)];
        let line = match super::spawn::spawn(Some(argv)) {
            Ok(pid) => case(n, pid),
            Err(_) => String::from("spawn refused"),
        };
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[CAP-LIFE] ").str(name.as_bytes()).str(b" ").str(line.as_bytes()).end();
    }
}

fn case(n: usize, pid: u32) -> String {
    let Some(team) = until(|| {
        let m = watch::members(pid);
        (m.len() == MEMBERS && (n != 2 || watch::in_call(pid))).then_some(m)
    }) else {
        return format!("LEAKED pid {}: never seen with eight threads (members {})", pid, watch::members(pid).len());
    };
    if n == 2 {
        crate::process::exit::teardown(pid, 128 + SIGKILL, true);
    }
    let gone = until(|| (team.iter().all(|&t| PROCESS_TABLE.find_by_pid(t).is_none()) && !held::holds(pid)).then_some(()));
    let open = held::holds(pid);
    let taken = pid_taken(pid);
    let left: Vec<u32> = team.iter().copied().filter(|&t| PROCESS_TABLE.find_by_pid(t).is_some()).collect();
    if gone.is_some() && !open && !taken {
        format!("pid {} threads {}: table closed, pid free", pid, MEMBERS - 1)
    } else {
        format!("LEAKED pid {}: table open {}, pid taken {}, pids still running {:?}", pid, open, taken, left)
    }
}

/// `f` first answer within the deadline, yielding between looks.
fn until<T>(mut f: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = crate::time::timestamp_millis().saturating_add(DEADLINE_MS);
    loop {
        if let Some(v) = f() {
            return Some(v);
        }
        if crate::time::timestamp_millis() >= deadline {
            return None;
        }
        crate::sched::yield_now();
    }
}
