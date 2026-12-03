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

//! The order MkJob's safety rests on, held to the kernel's own source, in
//! the style thread_refusal uses: a stop flags a process under its state
//! lock, so every path that makes a process Running must read the flag
//! under that lock before it stores Running; a thread made in a stopped
//! group must carry the flag before any CPU can claim it; and the one
//! creator of threads outside a group must be held to the guest's
//! supervisor, since MkJob's re-walk relies on no such creator reaching a
//! group it stops (docs/kernel/job-control-stop.md).

const CLAIM: &str = include_str!("../../../../src/process/scheduler/selection/claim.rs");
const HAND_OFF: &str = include_str!("../../../../src/process/scheduler/preemption/hand_off.rs");
const THREAD_SPAWN: &str = include_str!("../../../../src/process/core/table/thread_spawn.rs");
const FOREIGN_THREAD: &str = include_str!("../../../../src/process/foreign/thread.rs");

/// The body of `fn name(` in `src`, to its closing brace at column 0.
fn body<'a>(src: &'a str, name: &str) -> &'a str {
    let at = src.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("fn {name}"));
    let rest = &src[at..];
    &rest[..rest.find("\n}").unwrap_or_else(|| panic!("end of {name}"))]
}

/// Position of `needle` in `hay`, which must hold it exactly once.
fn once(hay: &str, needle: &str) -> usize {
    assert_eq!(hay.matches(needle).count(), 1, "{needle:?} once");
    hay.find(needle).unwrap()
}

#[test]
fn claim_reads_the_stop_flag_under_the_state_lock_before_it_stores_running() {
    let b = body(CLAIM, "claim");
    let lock = once(b, "let mut state = pcb.state.lock();");
    let check = once(b, "*state == ProcessState::Ready && !pcb.is_stopped()");
    let store = once(b, "*state = ProcessState::Running;");
    assert!(lock < check && check < store, "lock, then Ready and not stopped, then Running");
}

#[test]
fn run_on_refuses_a_stopped_process_before_it_stores_running() {
    let b = body(HAND_OFF, "run_on");
    let lock = once(b, "let mut state = pcb.state.lock();");
    let check = once(b, "if pcb.is_stopped() {");
    let refuse = check + b[check..].find("return false;").expect("refused");
    let store = once(b, "*state = ProcessState::Running;");
    assert!(lock < check && check < refuse && refuse < store);
}

#[test]
fn a_thread_carries_its_creators_stop_flag_before_it_enters_the_table() {
    // Every native thread is built here: spawn_thread and spawn_thread_in
    // come through it, and MkForeignThread calls it directly.
    assert!(body(THREAD_SPAWN, "spawn_thread_in").contains("spawn_thread_parked(parent_pid, entry, stack)?"));
    let b = body(THREAD_SPAWN, "spawn_thread_parked");
    let lock = once(b, "let _creator = parent.state.lock();");
    let flag = once(b, "pcb.stopped.store(parent.is_stopped(), Ordering::Release);");
    let add = once(b, "PROCESS_TABLE.add(pcb);");
    assert!(lock < flag && flag < add, "flag read under the creator's lock, set before the table");
}

#[test]
fn a_foreign_thread_is_made_only_by_the_guests_supervisor() {
    let b = body(FOREIGN_THREAD, "sys_foreign_thread");
    let check = once(b, "if super::registry::supervisor_of(pid) != Some(caller) {");
    let refuse = check + b[check..].find("return ERRNO_PERM;").expect("refused");
    let spawn = once(b, "spawn_thread_parked(pid, entry, rsp)");
    assert!(check < refuse && refuse < spawn, "the supervisor check comes before the thread is made");
}
