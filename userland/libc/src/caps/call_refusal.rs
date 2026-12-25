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

//! Plain words for a refusal of one object call: where an errno means one
//! thing for this call, these words say that thing (EAGAIN from object_new
//! is the quota of the program, from ep_send that no receiver was waiting,
//! from ntf_wait that no bits were pending); otherwise the words of
//! refusal_words, which every call shares.

use super::refusal_words::refusal_words;

/// EPERM can also come before the call is looked at: a program that has
/// given up every power, or whose powers ran out, may make none of these.
macro_rules! or_spent {
    ($words:literal) => {
        concat!($words, "; or this program has no powers left to make the call")
    };
}

/// The object calls of nonos_libc, for `call_refusal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectCall {
    New,
    Send,
    Call,
    Receive,
    Reply,
    /// ep_reply_receive: answer the call taken, then wait for the next.
    ReplyReceive,
    Signal,
    Wait,
    Copy,
    Mint,
    Move,
    Delete,
    Revoke,
    Identify,
    /// mk_cap_grant: give another program powers this one holds.
    CapGrant,
    /// mk_cap_revoke: take powers back from a program.
    CapRevoke,
}

/// What the refusal `errno` (negative, as the call returns it) of `call`
/// means, in plain words.
pub fn call_refusal(call: ObjectCall, errno: i64) -> &'static str {
    use ObjectCall::*;
    match (call, errno) {
        (New, -11) => "this program already holds as many objects as it may",
        (New, -16) | (Copy, -16) | (Mint, -16) | (Move, -16) => {
            "the slot to put it in is already taken"
        }
        (New, -1) => or_spent!("this program may not make objects"),
        (New, -22) => "that is not a kind of object that can be made",
        (Send, -11) | (Call, -11) => "no receiver was waiting to take the capability sent with it",
        (Send, -1) | (Call, -1) => {
            or_spent!("the endpoint is not held with the right to send, or to pass a capability on")
        }
        (Send, -22) | (Call, -22) => {
            "that is not an endpoint, the message is over 64 bytes, or the receiver has no free \
             slot for the capability sent with it"
        }
        (Send, -32) | (Call, -32) => {
            "the call was cancelled: the endpoint was taken back, or the receiver ended"
        }
        (Receive, -11) => "no message was waiting",
        (Receive, -1) => or_spent!("the endpoint is not held with the right to receive"),
        (Receive, -22) => {
            "that is not an endpoint, or the slot to land a capability in is not free"
        }
        (Receive, -114) => "this thread still owes a reply to the call it took",
        (Reply, -1) => or_spent!("this thread holds no call to answer"),
        (ReplyReceive, -1) => or_spent!(
            "this thread holds no call to answer, or the endpoint is not held with the right \
             to receive"
        ),
        (ReplyReceive, -22) => {
            "that is not an endpoint, the reply is over 64 bytes, or the slot to land a \
             capability in is not free"
        }
        (ReplyReceive, -32) => {
            "the reply was sent, but the wait for the next message was cancelled: the endpoint \
             was taken back"
        }
        (Signal, -1) => or_spent!("the notification is not held with the right to signal"),
        (Signal, -22) | (Wait, -22) => "that is not a notification",
        (Wait, -11) => "no bits were pending",
        (Wait, -1) => or_spent!("the notification is not held with the right to wait"),
        (Wait, -12) => "the kernel has no memory to list this wait",
        (Copy, -1) | (Mint, -1) => {
            or_spent!(
                "rights only narrow, a badge is set once, and only on an endpoint or notification"
            )
        }
        (Copy, -11) | (Mint, -11) | (Move, -11) | (Delete, -11) | (Revoke, -11) => {
            "the kernel has counted all the capability changes it can make until it restarts"
        }
        (Move, -1) => or_spent!("the table it would move to does not take this kind"),
        (Copy, -9) | (Mint, -9) | (Move, -9) => {
            "that handle is not valid, or the source and target are the same slot"
        }
        (Move, -12) | (Delete, -12) | (Revoke, -12) => {
            "the kernel has no memory to wake the threads this would release"
        }
        (Revoke, -5) | (Move, -5) | (Delete, -5) => {
            "the kernel found its capability records inconsistent and refused"
        }
        (CapGrant, -1) => {
            "this program may give only powers it holds, with Admin, and only those the other \
             program's manifest allows; or that program does not exist"
        }
        (CapRevoke, -1) => {
            "this program may take powers back from itself, or with Admin from a program it \
             started; some system services answer to init alone; or that program does not exist; \
             or this program has no powers left to make the call"
        }
        (Delete, -1) | (Revoke, -1) | (Identify, -1) => {
            "this program has no powers left to make the call"
        }
        _ => refusal_words(errno),
    }
}
