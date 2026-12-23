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

/// The object calls of nonos_libc, for `call_refusal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectCall {
    New,
    Send,
    Call,
    Receive,
    Reply,
    Signal,
    Wait,
    Copy,
    Mint,
    Move,
    Delete,
    Revoke,
    Identify,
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
        (New, -1) => "this program may not make objects",
        (New, -22) => "that is not a kind of object that can be made, or not a slot",
        (Send, -11) | (Call, -11) => "no receiver was waiting to take the capability sent with it",
        (Send, -1) | (Call, -1) => {
            "the endpoint is not held with the right to send, or to pass a capability on"
        }
        (Send, -22) | (Call, -22) => "that is not an endpoint, or the message is over 64 bytes",
        (Send, -32) | (Call, -32) => {
            "the call was cancelled: the endpoint was taken back, or the receiver ended"
        }
        (Receive, -11) => "no message was waiting",
        (Receive, -1) => "the endpoint is not held with the right to receive",
        (Receive, -22) => {
            "that is not an endpoint, or the slot to land a capability in is not free"
        }
        (Receive, -114) => "this thread still owes a reply to the call it took",
        (Reply, -1) => "this thread holds no call to answer",
        (Signal, -1) => "the notification is not held with the right to signal",
        (Signal, -22) | (Wait, -22) => "that is not a notification",
        (Wait, -11) => "no bits were pending",
        (Wait, -1) => "the notification is not held with the right to wait",
        (Wait, -12) => "the kernel has no memory to list this wait",
        (Copy, -1) | (Mint, -1) => {
            "rights only narrow, a badge is set once, and only on an endpoint or notification"
        }
        (Move, -1) => "the table it would move to does not take this kind",
        (Move, -12) | (Delete, -12) | (Revoke, -12) => {
            "the kernel has no memory to wake the threads this would release"
        }
        (Revoke, -5) | (Move, -5) | (Delete, -5) => {
            "the kernel found its capability records inconsistent and refused"
        }
        _ => refusal_words(errno),
    }
}
