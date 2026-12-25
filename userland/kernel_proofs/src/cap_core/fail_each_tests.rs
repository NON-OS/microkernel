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

//! Every object call with each of its allocations failing in turn, as the
//! kernel runs it (capabilities::calls and ::held: the room a step needs
//! first, then the step, under the one lock): grants (a copy, a mint),
//! moves, deletes, revokes, the endpoint and notification calls, making an
//! object, opening a table and joining one, from the world of
//! low_memory_tests with every table cut to its length. A call the kernel
//! gives room first (capabilities::held and ::calls, core::room) has each
//! allocation of that room fail in turn; a call with no room, each
//! allocation it makes at all, until it makes no allocation past the one
//! named. Where an allocation fails the call is
//! refused for want of memory (ENOMEM) and leaves the world exactly as it
//! was, nothing half made, and once memory is back it runs. A call with no
//! room makes no allocation at all. The invariants hold after every
//! try, and once each world is freed every byte is back. A failure past the
//! room the call took ends the kernel; here it ends the child process the
//! call runs in, and the parent names the call and the allocation.

use std::process::Command;

use super::core_rule::life::Held;
use super::core_rule::room::{room, room_join, room_open, room_wait, room_woken};
use super::low_memory_tests::{call, tight, world, Came, CALLS};
use super::low_memory_walk_tests::print;
use crate::proofs::proofs_4::ipc_wipe::watch::{allocs_during, live_bytes, with_nth_alloc_failing};

/// The room `name` is given first, as call() takes it (low_memory_tests),
/// for the processes and slots it names there; None for a call with none.
fn room_of(h: &mut Held, name: &str) -> Option<bool> {
    Some(match name {
        "new" => room(h, 1),
        "move" | "delete" | "revoke" => room_woken(h),
        "wait" => room_wait(h, 1, 100, 2),
        "open" => room_open(h, 3, 64),
        "join" => room_join(h, 1, 103),
        _ => return None,
    })
}

/// How many allocations may fail in turn: those of the room of `name`, or
/// with no room, every one the call makes.
fn failing(name: &str) -> u64 {
    let mut h = world();
    tight(&mut h);
    match allocs_during(|| room_of(&mut h, name)) {
        (n, Some(true)) => n,
        (_, Some(false)) => panic!("{name}: no room with the heap free"),
        (_, None) => MOST,
    }
}

const ENV: &str = "NONOS_FAIL_EACH_CALL";
/// More allocations than any one call makes.
const MOST: u64 = 4096;

/// One call with each allocation failing in turn, in its own process: run
/// by the test below.
#[test]
fn one_object_call_with_each_allocation_failing() {
    let Ok(name) = std::env::var(ENV) else { return };
    let start = live_bytes();
    let mut refused = 0;
    let last = failing(&name);
    for n in 0..MOST {
        println!("AT {n}");
        let mut h = world();
        tight(&mut h);
        let before = print(&h);
        let (failed, got) = if n < last {
            with_nth_alloc_failing(n, || call(&mut h, &name))
        } else {
            (false, call(&mut h, &name))
        };
        let bad = super::invariants::broken(&h);
        assert!(bad.is_empty(), "{name}, allocation {n} failing: {bad:?}");
        if !failed {
            assert_eq!(got, Came::Ran, "{name} with every allocation let through");
            println!("FAIL EACH {name}: {n} allocations, {refused} refused");
            drop((h, before));
            assert_eq!(live_bytes(), start, "{name}: the world kept bytes after it was freed");
            return;
        }
        match got {
            Came::NoMemory => {
                refused += 1;
                assert_eq!(print(&h), before, "{name}, allocation {n} failing: half made");
                assert_eq!(call(&mut h, &name), Came::Ran, "{name} once memory is back");
            }
            Came::Ran => panic!("{name}, allocation {n} failing: ran without its room"),
            Came::Refused(why) => panic!("{name}, allocation {n} failing: refused {why:?}"),
        }
        drop((h, before));
        assert_eq!(live_bytes(), start, "{name}: the world kept bytes after it was freed");
    }
    panic!("{name} made more than {MOST} allocations");
}

#[test]
fn every_object_call_with_each_allocation_failing_refuses_plainly_or_runs_whole() {
    let me = std::env::current_exe().unwrap();
    let path = module_path!().split_once("::").unwrap().1;
    let test = format!("{path}::one_object_call_with_each_allocation_failing");
    let mut failing = Vec::new();
    let mut tried = 0;
    for name in CALLS {
        let out = Command::new(&me)
            .args([test.as_str(), "--exact", "--nocapture", "--test-threads=1"])
            .env(ENV, name)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr);
        let at = text.lines().filter_map(|l| l.strip_prefix("AT ")).next_back().unwrap_or("?");
        if !out.status.success() {
            failing.push(format!("{name} with allocation {at} failing:\n{}", tail(&text)));
            continue;
        }
        let said = text.lines().find_map(|l| l.strip_prefix(&format!("FAIL EACH {name}: ")));
        let Some(said) = said else { panic!("{name} did not run:\n{text}") };
        let refusals = said.split(", ").nth(1).and_then(|r| r.strip_suffix(" refused"));
        tried += refusals.and_then(|r| r.parse::<usize>().ok()).unwrap_or(0);
    }
    assert!(failing.is_empty(), "{}", failing.join("\n\n"));
    // Each room the calls take: 7 for a make, 1 for each wake list, 2 to
    // list a waiter, 7 to open a table and 2 to join one.
    assert!(tried >= 21, "{tried} allocations refused in all: the rooms made too few");
}

/// The last lines of a child's output, where it says why it ended.
fn tail(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(8)..].join("\n")
}
