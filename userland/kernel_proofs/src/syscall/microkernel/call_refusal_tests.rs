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

//! Plain words for a refusal of each object call (nonos_libc call_refusal):
//! every errno each call answers (its handler in
//! src/syscall/microkernel/capability) reads as something other than the
//! bare refusal, and where one errno means different things in different
//! calls, the words say which.

#[path = "../../../../libc/src/caps/call_refusal.rs"]
mod call_refusal;
#[path = "../../../../libc/src/caps/refusal_words.rs"]
mod refusal_words;

use call_refusal::{call_refusal, ObjectCall, ObjectCall::*};

const BARE: &str = "the call was refused";
const PERM: i64 = -1;
const NOENT: i64 = -2;
const SRCH: i64 = -3;
const IO: i64 = -5;
const AGAIN: i64 = -11;
const NOMEM: i64 = -12;
const FAULT: i64 = -14;
const BUSY: i64 = -16;
const INVAL: i64 = -22;
const NOSPC: i64 = -28;
const PIPE: i64 = -32;
const TIMEDOUT: i64 = -110;
const ALREADY: i64 = -114;

/// Every errno `call` answers, as its handler can return them.
fn answers(call: ObjectCall) -> &'static [i64] {
    match call {
        New => &[SRCH, INVAL, BUSY, PERM, AGAIN, NOSPC, NOMEM],
        Send => &[SRCH, INVAL, NOENT, PERM, AGAIN, BUSY, FAULT, PIPE, NOMEM],
        Call => &[SRCH, INVAL, NOENT, PERM, AGAIN, BUSY, FAULT, PIPE, NOMEM],
        Receive => &[SRCH, INVAL, NOENT, PERM, AGAIN, TIMEDOUT, ALREADY, BUSY, FAULT, PIPE, NOMEM],
        Reply => &[SRCH, PERM, BUSY, FAULT, INVAL, NOMEM],
        ReplyReceive => &[SRCH, INVAL, NOENT, PERM, BUSY, FAULT, PIPE, NOMEM],
        Signal => &[SRCH, INVAL, NOENT, PERM, BUSY, NOMEM],
        Wait => &[SRCH, INVAL, NOENT, PERM, AGAIN, TIMEDOUT, BUSY, FAULT, NOMEM],
        Copy | Mint => &[SRCH, INVAL, NOENT, BUSY, PERM, AGAIN, NOMEM],
        Move => &[SRCH, INVAL, NOENT, BUSY, PERM, AGAIN, NOMEM, IO],
        Delete | Revoke => &[SRCH, INVAL, NOENT, AGAIN, NOMEM, IO, PERM],
        Identify => &[SRCH, INVAL, NOENT, FAULT, PERM],
        CapGrant | CapRevoke => &[PERM],
    }
}

const CALLS: [ObjectCall; 16] = [
    New,
    Send,
    Call,
    Receive,
    Reply,
    ReplyReceive,
    Signal,
    Wait,
    Copy,
    Mint,
    Move,
    Delete,
    Revoke,
    Identify,
    CapGrant,
    CapRevoke,
];

#[test]
fn every_answer_of_every_call_has_plain_words() {
    for call in CALLS {
        for &errno in answers(call) {
            assert_ne!(call_refusal(call, errno), BARE, "{call:?} {errno} has no words");
        }
    }
}

#[test]
fn an_errno_that_means_one_thing_in_a_call_says_that_thing() {
    assert_ne!(
        call_refusal(New, AGAIN),
        call_refusal(Send, AGAIN),
        "quota, not a missing receiver"
    );
    assert_ne!(
        call_refusal(Send, AGAIN),
        call_refusal(Wait, AGAIN),
        "a missing receiver, not nothing pending"
    );
    assert_ne!(
        call_refusal(Reply, PERM),
        call_refusal(Signal, PERM),
        "no call to answer, not a missing right"
    );
    assert_ne!(
        call_refusal(New, BUSY),
        call_refusal(Send, BUSY),
        "a slot taken, not a thread in a call"
    );
    assert!(call_refusal(Reply, PERM).contains("no call to answer"));
    assert!(call_refusal(Wait, AGAIN).contains("no bits"));
}

#[test]
fn an_errno_with_one_meaning_reads_the_same_in_every_call() {
    for call in CALLS {
        assert_eq!(call_refusal(call, SRCH), refusal_words::refusal_words(SRCH), "{call:?}");
        assert_eq!(call_refusal(call, NOENT), refusal_words::refusal_words(NOENT), "{call:?}");
    }
}

#[test]
fn a_refused_grant_or_revoke_says_what_it_needs() {
    assert_ne!(call_refusal(CapGrant, PERM), refusal_words::refusal_words(PERM));
    assert_ne!(call_refusal(CapRevoke, PERM), refusal_words::refusal_words(PERM));
    assert_ne!(call_refusal(CapGrant, PERM), call_refusal(CapRevoke, PERM));
    assert!(call_refusal(CapGrant, PERM).contains("manifest"));
    assert!(call_refusal(CapRevoke, PERM).contains("init"));
}

#[test]
fn a_change_refused_for_its_clock_does_not_read_as_a_quota() {
    for call in [Copy, Mint, Move, Delete, Revoke] {
        assert_ne!(call_refusal(call, AGAIN), call_refusal(New, AGAIN), "{call:?}");
        assert_ne!(call_refusal(call, AGAIN), refusal_words::refusal_words(AGAIN), "{call:?}");
    }
}

/// Every call is refused with EPERM, before its handler, to a program with
/// no powers left (src/syscall/contract/cap_table/mk.rs).
#[test]
fn every_call_refused_before_it_runs_says_so() {
    for call in CALLS {
        if call == CapGrant {
            continue;
        }
        assert!(
            call_refusal(call, PERM).contains("no powers left"),
            "{call:?}: {}",
            call_refusal(call, PERM)
        );
    }
}

#[test]
fn a_reply_receive_cut_off_after_its_reply_says_the_reply_went() {
    assert!(call_refusal(ReplyReceive, PIPE).contains("reply was sent"));
    assert!(call_refusal(ReplyReceive, PERM).contains("no call to answer"));
    assert!(call_refusal(ReplyReceive, PERM).contains("right to receive"));
}

/// A capability sent to a receiver whose landing slot is held is refused
/// with EINVAL (core::ipc::transfer, NoLanding): the words say so.
#[test]
fn a_send_with_nowhere_to_land_says_so() {
    for call in [Send, Call] {
        assert!(call_refusal(call, INVAL).contains("no free slot"), "{call:?}");
    }
}
