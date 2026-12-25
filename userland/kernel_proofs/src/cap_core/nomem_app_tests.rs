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

//! Out of memory as a program sees it, one test for each family of calls:
//! the object table calls (cap_copy, cap_mint, cap_move, cap_delete,
//! cap_revoke), object_new, the notification calls and thread_spawn. Each
//! call of the family is made with the kernel heap full in the world of
//! low_memory_tests, as the kernel makes it (the room first, then the
//! step), and is refused for want of memory and changes nothing; once
//! memory is back it runs. The syscall of the family answers that refusal
//! ERRNO_NOMEM, held to its source: the arm, and every syscall of the
//! family reaching it. nonos_libc has plain words for ENOMEM from each of
//! those calls, and a std program prints "Cannot allocate memory" for it,
//! as glibc words it. The endpoint calls take no room and make no
//! allocation (fail_each_tests): with the heap full they are never refused
//! for want of memory, and their errno map still answers one ENOMEM.

use super::low_memory_tests::{call, tight, world, Came};
use crate::proofs::proofs_4::ipc_wipe::watch::with_heap_left;

#[path = "../../../libc/src/caps/call_refusal.rs"]
mod call_refusal;
#[path = "../../../libc/src/caps/refusal_words.rs"]
mod refusal_words;

use call_refusal::{call_refusal, ObjectCall, ObjectCall::*};

const ERRNOS: &str = include_str!("../../../../src/syscall/microkernel/errnos.rs");
const OBJECTS: &str = include_str!("../../../../src/syscall/microkernel/capability/objects.rs");
const ENDPOINT: &str = include_str!("../../../../src/syscall/microkernel/capability/endpoint.rs");
const REFUSAL: &str = include_str!("../../../../src/syscall/microkernel/capability/refusal.rs");
const KEPT_OUT: &str = include_str!("../../../../src/syscall/microkernel/capability/kept_out.rs");
const CALLS_RS: &str = include_str!("../../../../src/capabilities/calls.rs");
const HELD_RS: &str = include_str!("../../../../src/capabilities/held.rs");
const THREAD: &str = include_str!("../../../../src/syscall/microkernel/process/thread.rs");
const SPAWN: &str = include_str!("../../../../src/process/core/table/thread_spawn.rs");
const STD_TEXT: &str = include_str!("../../../../toolchain/nonos-std/sys/io/error/nonos/text.rs");
const STD_ERRNO: &str = include_str!("../../../../toolchain/nonos-std/sys/pal/nonos/errno.rs");

const ENOMEM: i64 = -12;

/// Each line must be in `text`, the source named `name`.
fn holds(name: &str, text: &str, lines: &[&str]) {
    for line in lines {
        assert!(text.contains(line), "{name} no longer has: {line}");
    }
}

/// The errno is the kernel's ENOMEM, and a std program words it as glibc.
fn errno_is_nomem() {
    holds("errnos.rs", ERRNOS, &["pub const ERRNO_NOMEM: i64 = -12;"]);
    holds("nonos-std errno.rs", STD_ERRNO, &["pub const ENOMEM: i32 = 12;"]);
    holds("nonos-std text.rs", STD_TEXT, &["ENOMEM => \"Cannot allocate memory\","]);
}

/// The words nonos_libc gives for ENOMEM from `call`: plain, and about
/// memory, not the bare words every refusal falls back to.
fn libc_words(call: ObjectCall) {
    let words = call_refusal(call, ENOMEM);
    assert_ne!(words, "the call was refused", "{call:?}: no words for ENOMEM");
    assert!(words.contains("memory"), "{call:?}: ENOMEM is not told as memory: {words}");
}

/// `name` with the heap full is refused for want of memory and changes
/// nothing; once memory is back it runs.
fn refused_for_memory(name: &str) {
    let mut h = world();
    tight(&mut h);
    let got = with_heap_left(0, || call(&mut h, name));
    assert_eq!(got, Came::NoMemory, "{name} with the heap full");
    assert!(super::invariants::broken(&h).is_empty(), "{name}: the world broke");
    assert_eq!(call(&mut h, name), Came::Ran, "{name} once memory is back");
}

#[test]
fn table_calls_out_of_memory_reach_the_program_as_enomem() {
    // Copy and mint fill an empty slot and wake nobody: they take no room.
    for name in ["move", "delete", "revoke"] {
        refused_for_memory(name);
    }
    for name in ["copy", "mint"] {
        let mut h = world();
        tight(&mut h);
        assert_eq!(with_heap_left(0, || call(&mut h, name)), Came::Ran, "{name}");
    }
    holds(
        "held.rs",
        HELD_RS,
        &[
            "if empties(call) && !super::core::room::room_woken(h) {",
            "return (Err(RunFail::NoMemory), Vec::new());",
        ],
    );
    holds(
        "objects.rs",
        OBJECTS,
        &[
            "Err(held::RunFail::NoMemory) => ERRNO_NOMEM,",
            "run(Call::Copy { src: h(src)?, dst: h(dst)?, rights: rights_of(rights)? })",
            "run(Call::Mint { src, dst, rights, badge })",
            "run(Call::Move { src: h(src)?, dst: h(dst)? })",
            "run(Call::Delete { slot })",
            "run(Call::Revoke { slot })",
        ],
    );
    errno_is_nomem();
    for c in [Copy, Mint, Move, Delete, Revoke] {
        libc_words(c);
    }
}

#[test]
fn object_new_out_of_memory_reaches_the_program_as_enomem() {
    refused_for_memory("new");
    holds(
        "calls.rs",
        CALLS_RS,
        &["if !super::core::room::room(h, c.group) {", "return Err(MakeFail::NoMemory);"],
    );
    holds(
        "endpoint.rs",
        ENDPOINT,
        &[
            "pub fn sys_obj_new(",
            "calls::make(&c, kind, h(dst)?)",
            "calls::MakeFail::NoMemory => ERRNO_NOMEM,",
        ],
    );
    errno_is_nomem();
    libc_words(New);
}

#[test]
fn notification_out_of_memory_reaches_the_program_as_enomem() {
    refused_for_memory("wait");
    // A signal wakes the threads the notification lists, which needs no
    // allocation: never refused for want of memory.
    let mut h = world();
    tight(&mut h);
    assert_eq!(with_heap_left(0, || call(&mut h, "signal")), Came::Ran);
    holds(
        "calls.rs",
        CALLS_RS,
        &["if !super::core::room::room_wait(h, c.group, c.tid, n) {", ".ok_or(Fail::NoMemory)?;"],
    );
    holds("refusal.rs", REFUSAL, &["Fail::NoMemory => ERRNO_NOMEM,"]);
    holds(
        "kept_out.rs",
        KEPT_OUT,
        &["_ => calls::wait(c, n, until).map_err(|e| fail(e, polled)),"],
    );
    holds("endpoint.rs", ENDPOINT, &["let bits = waited(&c, n, until, polled)?;"]);
    errno_is_nomem();
    libc_words(Wait);
    libc_words(Signal);
}

#[test]
fn endpoint_calls_are_never_out_of_memory() {
    for name in ["send", "send_cap", "call", "receive", "reply"] {
        let mut h = world();
        tight(&mut h);
        let got = with_heap_left(0, || call(&mut h, name));
        assert_ne!(got, Came::NoMemory, "{name} with the heap full");
        assert!(super::invariants::broken(&h).is_empty(), "{name}: the world broke");
    }
    // Were one refused for want of memory, the map answers ENOMEM, and the
    // words of each call say so.
    holds("refusal.rs", REFUSAL, &["Fail::NoMemory => ERRNO_NOMEM,"]);
    for c in [Send, Call, Receive, Reply, ReplyReceive] {
        libc_words(c);
    }
}

#[test]
fn thread_spawn_out_of_memory_reaches_the_program_as_enomem() {
    refused_for_memory("join");
    holds(
        "held.rs",
        HELD_RS,
        &["if !super::core::room::room_join(held, group, tid) {", "return false;"],
    );
    holds(
        "thread_spawn.rs",
        SPAWN,
        &[
            "if !crate::capabilities::held::join_thread(thread.thread_group_id(), key, tid) {",
            "return Err(unstarted(tid, \"no memory for the thread in the capability table\"));",
        ],
    );
    // Every refusal of a spawn but the thread limit (EAGAIN) answers ENOMEM.
    holds(
        "thread.rs",
        THREAD,
        &["Err(crate::process::core::NO_THREAD_ROOM) => ERRNO_AGAIN,", "Err(_) => ERRNO_NOMEM,"],
    );
    errno_is_nomem();
}
