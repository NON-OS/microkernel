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

//! No thread of a group being ended runs on
//! (adr/0006-clang-lld-image-bound-tool-children.md, the backstop). A thread
//! made while its group is flagged is refused or flagged in every order of
//! its insert and its read against the flag of the leader and the walk of
//! the members, with the leader live or reaped; and a syscall of a flagged
//! thread parks on entry and before it returns to user.

use super::super::local_build::{at, body};

const END: &str = include_str!("../../../../../src/process/core/table/thread_end.rs");
const ENDING: &str = include_str!("../../../../../src/process/core/ending.rs");
const ENTRY: &str = include_str!("../../../../../src/arch/x86_64/syscall/manager/entry.rs");
const SVC: &str = include_str!("../../../../../src/arch/aarch64/exceptions/handlers/svc.rs");
const ECALL: &str = include_str!("../../../../../src/arch/riscv64/interrupts/handlers/syscall.rs");
const PARK: &str = include_str!("../../../../../src/process/exit/park.rs");

#[derive(Clone, Copy)]
enum Step {
    Insert,
    Read,
    FlagLeader,
    Walk,
}

/// Whether the new thread ends refused or flagged, a step of the flagger
/// where `picks` is true. A reaped leader has no record to flag: the walk
/// flags the creator and every member it finds.
fn held(spawn: [Step; 2], leader_live: bool, picks: [bool; 4]) -> bool {
    let flagger = [Step::FlagLeader, Step::Walk];
    let (mut s, mut f) = (0, 0);
    let (mut inserted, mut leader, mut creator, mut thread, mut refused) =
        (false, false, false, false, false);
    for take_flagger in picks {
        let step = if (take_flagger && f < 2) || s == 2 {
            f += 1;
            flagger[f - 1]
        } else {
            s += 1;
            spawn[s - 1]
        };
        match step {
            Step::Insert => inserted = true,
            Step::Read => refused = creator || (leader_live && leader),
            Step::FlagLeader => leader = leader_live,
            Step::Walk => (creator, thread) = (true, inserted),
        }
    }
    refused || thread
}

fn every_order(spawn: [Step; 2], leader_live: bool) -> bool {
    (0..16u8).all(|m| held(spawn, leader_live, core::array::from_fn(|k| m & (1 << k) != 0)))
}

#[test]
fn a_read_after_the_insert_refuses_or_is_walked_with_the_leader_live_or_reaped() {
    assert!(every_order([Step::Insert, Step::Read], true));
    assert!(every_order([Step::Insert, Step::Read], false));
}

#[test]
fn a_read_before_the_insert_lets_a_thread_run_on() {
    assert!(!every_order([Step::Read, Step::Insert], true));
}

#[test]
fn the_spawn_reads_the_creator_and_the_leader_after_a_full_fence() {
    let f = body(END, "pub(super) fn parent_ended(");
    let fenced = at(f, "fence(Ordering::SeqCst);");
    assert!(fenced < at(f, "is_ending(parent) || leader.is_some_and(|l| is_ending(&l))"));
}

#[test]
fn a_syscall_of_a_flagged_thread_parks_on_entry_and_before_it_returns() {
    let parks = "crate::process::exit::park_if_ending();";
    let f = body(ENTRY, "pub(super) extern \"C\" fn syscall_handler(");
    let (first, last) = (at(f, parks), f.rfind(parks).unwrap_or(0));
    assert!(at(f, "kernel_entry();") < first && first < at(f, "let value = handle("));
    assert!(at(f, "let value = handle(") < last && last < at(f, "kernel_exit();"));
    let f = body(SVC, "pub(super) fn dispatch(");
    assert!(at(f, parks) < at(f, "match SyscallNumber::from_u64("));
    assert!(at(f, "frame.x0 = result_word;") < f.rfind(parks).unwrap_or(0));
    let f = body(ECALL, "pub(super) fn dispatch_ecall(");
    assert!(at(f, parks) < at(f, "match SyscallNumber::from_u64("));
    assert!(at(f, "frame.a0 = result_word as usize;") < f.rfind(parks).unwrap_or(0));
    let f = body(PARK, "pub(crate) fn park_if_ending(");
    assert!(at(f, "if !crate::process::core::ending::current_is_ending() {") < at(f, "park(pid);"));
}
