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

//! The edges of who may call and when (core::life::owned,
//! core::rendezvous::enter and carry): a pid one past the last table is
//! no caller, a thread outside the process may not use its endpoints, and
//! a capability rides with its message only while the clock has room for
//! both.

use super::core_rule::ipc::{IpcError, Msg};
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{receive, send, Now};
use super::core_rule::waits::Refused;
use super::core_rule::{Cap, Pid, KIND_ENDPOINT, KIND_NOTIFICATION};

const C: u32 = 1;
const KC: usize = 0xC000;
const CT: u32 = 11;
const S: u32 = 2;
const KS: usize = 0x5000;
const ST: u32 = 21;
const NOTE: u32 = 2;

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 8);
    open(&mut h, S, KS, 1 << CLASS_IPC, 8);
    join(&mut h, C, KC, CT);
    join(&mut h, S, KS, ST);
    let id = make(&mut h, S, KS, KIND_ENDPOINT, 1).unwrap();
    h.tables[C as usize].slots[1] = Some(Cap {
        object: id,
        kind: KIND_ENDPOINT,
        class: CLASS_IPC,
        rights: 1 | 4,
        badge: 3,
        parent: None,
        born: 0,
    });
    make(&mut h, C, KC, KIND_NOTIFICATION, NOTE).unwrap();
    h
}

#[test]
fn a_pid_one_past_the_last_table_is_no_caller() {
    let h = world();
    assert!(!h.owned(h.tables.len() as Pid, KC));
}

#[test]
fn a_thread_outside_the_process_may_not_send() {
    let mut h = world();
    let got = send(&mut h, C, KC, ST, 1, Msg::EMPTY, false, 0);
    assert_eq!(got, Err(Refused::Ipc(IpcError::NoCaller)), "ST belongs to S, not C");
}

/// The clock at `at` once S waits, then C sends carrying its notification.
fn carry_at(at: u64) -> (Held, Result<Now, Refused>) {
    let mut h = world();
    assert_eq!(receive(&mut h, S, KS, ST, 1, 4).unwrap().now, Now::Wait);
    h.clock = at;
    let got = send(&mut h, C, KC, CT, 1, Msg::EMPTY, false, NOTE).map(|w| w.now);
    (h, got)
}

#[test]
fn a_carried_capability_needs_room_on_the_clock_for_its_message() {
    let (h, got) = carry_at(u64::MAX - 2);
    assert_eq!(got, Ok(Now::Done(None)), "two ticks left is room for both");
    assert!(h.tables[S as usize].slots[4].is_some());
    let (h, got) = carry_at(u64::MAX - 1);
    assert_eq!(got, Err(Refused::Ipc(IpcError::ClockExhausted)));
    assert!(h.tables[S as usize].slots[4].is_none(), "nothing moved");
    assert!(h.tables[C as usize].slots[NOTE as usize].is_some());
}
