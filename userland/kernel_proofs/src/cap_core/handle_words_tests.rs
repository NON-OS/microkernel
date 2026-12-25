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

//! Each capability error a program can see, one test for each: a handle
//! that holds nothing, a handle past the table (EBADF, "that handle is not
//! valid"), a valid handle of an object of the wrong kind (EINVAL, kept
//! for that alone), and a right missing. Each is made through the core on a table built for
//! it, read through the errno map of the kernel (errno_of), and must have
//! the plain words of that call in nonos_libc (call_refusal), the ones a
//! person is shown: named here word for word, so a change to them is seen.
//! bench_switch_proofs holds the Terminal line that shows them.

use super::core_rule::ipc::{Msg, RIGHT_RECV, RIGHT_SEND, RIGHT_SIGNAL, RIGHT_WAIT};
use super::core_rule::life::{open, run, Held};
use super::core_rule::look::identify;
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{signal, wait};
use super::core_rule::rendezvous::{receive, send};
use super::core_rule::{Call, Handle, Pid, KIND_ENDPOINT, KIND_NOTIFICATION};

#[path = "../../../libc/src/caps/call_refusal.rs"]
mod call_refusal;
#[path = "../../../../src/syscall/microkernel/capability/errno_of.rs"]
mod errno_of;
#[path = "../../../libc/src/caps/refusal_words.rs"]
mod refusal_words;

use call_refusal::{call_refusal, ObjectCall, ObjectCall::*};

const C: Pid = 1;
const K: usize = 0xC1;
const T: Pid = 10;
const SLOTS: u32 = 16;
/// The endpoint and the notification C made, a copy of the notification
/// that may only wait and one that may only signal, a copy of the
/// endpoint that may only receive and one that may only send, and a slot
/// that holds nothing.
const EP: Handle = 1;
const NOTE: Handle = 2;
const WAIT_ONLY: Handle = 3;
const SIGNAL_ONLY: Handle = 4;
const RECV_ONLY: Handle = 5;
const SEND_ONLY: Handle = 6;
const EMPTY: Handle = 7;
const PAST: Handle = SLOTS + 4;

fn table() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, K, 1 << CLASS_IPC, SLOTS as usize);
    join(&mut h, C, K, T);
    make(&mut h, C, K, KIND_ENDPOINT, EP).unwrap();
    make(&mut h, C, K, KIND_NOTIFICATION, NOTE).unwrap();
    for (src, dst, rights) in [
        (NOTE, WAIT_ONLY, RIGHT_WAIT),
        (NOTE, SIGNAL_ONLY, RIGHT_SIGNAL),
        (EP, RECV_ONLY, RIGHT_RECV),
        (EP, SEND_ONLY, RIGHT_SEND),
    ] {
        run(&mut h, C, K, Call::Copy { src, dst, rights }).unwrap();
    }
    h
}

/// What `call`, made on a fresh table, is refused with: its errno.
fn errno(call: ObjectCall, at: Handle) -> i64 {
    let mut h = table();
    let m = Msg::EMPTY;
    let refused = match call {
        Signal => signal(&mut h, C, K, T, at, 1).err().map(errno_of::refused),
        Wait => wait(&mut h, C, K, T, at, true).err().map(errno_of::refused),
        Send => send(&mut h, C, K, T, at, m, false, 0).err().map(errno_of::refused),
        Call => send(&mut h, C, K, T, at, m, true, 0).err().map(errno_of::refused),
        Receive => receive(&mut h, C, K, T, at, 0).err().map(errno_of::refused),
        Copy => {
            let c = Call::Copy { src: at, dst: EMPTY + 1, rights: u16::MAX };
            run(&mut h, C, K, c).err().map(errno_of::refused)
        }
        Move => {
            let c = Call::Move { src: at, dst: EMPTY + 1 };
            run(&mut h, C, K, c).err().map(errno_of::refused)
        }
        Delete => run(&mut h, C, K, Call::Delete { slot: at }).err().map(errno_of::refused),
        Revoke => run(&mut h, C, K, Call::Revoke { slot: at }).err().map(errno_of::refused),
        Identify => identify(&mut h, C, K, at).err().map(errno_of::cap),
        New => make(&mut h, C, K, at as u8, EMPTY).err().map(errno_of::make),
        other => panic!("no case for {other:?}"),
    };
    refused.unwrap_or_else(|| panic!("{call:?} on {at} was not refused"))
}

/// Each `(call, handle)` is refused with `want` and told as `words`.
fn told(cases: &[(ObjectCall, Handle, i64, &str)]) {
    let mut wrong = Vec::new();
    for &(call, at, want, words) in cases {
        let got = errno(call, at);
        let said = call_refusal(call, got);
        std::println!("{call:?} on {at}: {got} \"{said}\"");
        if (got, said) != (want, words) {
            wrong.push(format!("{call:?} on {at}: {got} \"{said}\", not {want} \"{words}\""));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

const NOTHING: &str = "nothing is held at that handle";
const ENOENT: i64 = -2;
const EINVAL: i64 = -22;
const EPERM: i64 = -1;

#[test]
fn a_handle_that_holds_nothing_is_told_plainly() {
    told(&[
        (Signal, EMPTY, ENOENT, NOTHING),
        (Wait, EMPTY, ENOENT, NOTHING),
        (Send, EMPTY, ENOENT, NOTHING),
        (Call, EMPTY, ENOENT, NOTHING),
        (Receive, EMPTY, ENOENT, NOTHING),
        (Copy, EMPTY, ENOENT, NOTHING),
        (Delete, EMPTY, ENOENT, NOTHING),
        (Revoke, EMPTY, ENOENT, NOTHING),
        (Identify, EMPTY, ENOENT, NOTHING),
    ]);
}

const NOT_VALID: &str = "that handle is not valid";
/// Copy, mint and move also answer EBADF for a source and target that are
/// the same slot (core relink and derive), and say so.
const NOT_VALID_OR_SAME: &str =
    "that handle is not valid, or the source and target are the same slot";
const EBADF: i64 = -9;

#[test]
fn a_handle_past_the_table_is_named_not_valid() {
    told(&[
        (Signal, PAST, EBADF, NOT_VALID),
        (Wait, PAST, EBADF, NOT_VALID),
        (Send, PAST, EBADF, NOT_VALID),
        (Call, PAST, EBADF, NOT_VALID),
        (Receive, PAST, EBADF, NOT_VALID),
        (Copy, PAST, EBADF, NOT_VALID_OR_SAME),
        (Move, PAST, EBADF, NOT_VALID_OR_SAME),
        (Delete, PAST, EBADF, NOT_VALID),
        (Revoke, PAST, EBADF, NOT_VALID),
        (Identify, PAST, EBADF, NOT_VALID),
    ]);
    // Making an object into a slot past the table.
    let mut h = table();
    let e = make(&mut h, C, K, KIND_NOTIFICATION, PAST).unwrap_err();
    assert_eq!(errno_of::make(e), EBADF);
    assert_eq!(call_refusal(New, EBADF), NOT_VALID);
}

/// A copy or move onto its own slot: EBADF, and the words say so.
#[test]
fn a_copy_onto_its_own_slot_is_told_plainly() {
    let mut h = table();
    let same = Call::Copy { src: NOTE, dst: NOTE, rights: u16::MAX };
    let e = errno_of::refused(run(&mut h, C, K, same).unwrap_err());
    assert_eq!((e, call_refusal(Copy, e)), (EBADF, NOT_VALID_OR_SAME));
    let e = errno_of::refused(run(&mut h, C, K, Call::Move { src: EP, dst: EP }).unwrap_err());
    assert_eq!((e, call_refusal(Move, e)), (EBADF, NOT_VALID_OR_SAME));
}

/// The words for a handle that is not valid are never the words for an
/// object of the wrong kind, nor those for a slot that holds nothing.
#[test]
fn a_handle_not_valid_is_never_told_as_the_wrong_kind() {
    for call in [Signal, Wait, Send, Call, Receive, Copy, Mint, Move, Delete, Revoke, Identify, New]
    {
        let bad = call_refusal(call, EBADF);
        assert!(bad.starts_with(NOT_VALID), "{call:?}: {bad}");
        assert_ne!(bad, call_refusal(call, EINVAL), "{call:?}");
        assert_ne!(bad, call_refusal(call, ENOENT), "{call:?}");
        assert!(!call_refusal(call, EINVAL).contains("handle"), "{call:?}: EINVAL names a handle");
    }
}

#[test]
fn an_object_of_the_wrong_kind_is_told_plainly() {
    told(&[
        (Signal, EP, EINVAL, "that is not a notification"),
        (Wait, EP, EINVAL, "that is not a notification"),
        (
            Send,
            NOTE,
            EINVAL,
            "that is not an endpoint, the message is over 64 bytes, or the receiver has no free \
             slot for the capability sent with it",
        ),
        (
            Receive,
            NOTE,
            EINVAL,
            "that is not an endpoint, or the slot to land a capability in is not free",
        ),
        (New, 7, EINVAL, "that is not a kind of object that can be made"),
    ]);
}

#[test]
fn a_right_missing_is_told_plainly() {
    let spent = "; or this program has no powers left to make the call";
    let say = |w: &str| format!("{w}{spent}");
    let signal = say("the notification is not held with the right to signal");
    let wait = say("the notification is not held with the right to wait");
    let send = say("the endpoint is not held with the right to send, or to pass a capability on");
    let receive = say("the endpoint is not held with the right to receive");
    let copy =
        say("rights only narrow, a badge is set once, and only on an endpoint or notification");
    told(&[
        (Signal, WAIT_ONLY, EPERM, &signal),
        (Wait, SIGNAL_ONLY, EPERM, &wait),
        (Send, RECV_ONLY, EPERM, &send),
        (Call, RECV_ONLY, EPERM, &send),
        (Receive, SEND_ONLY, EPERM, &receive),
        (Copy, WAIT_ONLY, EPERM, &copy),
    ]);
}

/// None of them falls back to the bare words every refusal shares.
#[test]
fn every_case_has_words_of_its_own() {
    for call in [Signal, Wait, Send, Call, Receive, Copy, Delete, Revoke, Identify, New] {
        for errno in [ENOENT, EINVAL, EPERM, EBADF] {
            assert_ne!(call_refusal(call, errno), "the call was refused", "{call:?} {errno}");
        }
    }
    assert_eq!(refusal_words::refusal_words(ENOENT), NOTHING);
}
