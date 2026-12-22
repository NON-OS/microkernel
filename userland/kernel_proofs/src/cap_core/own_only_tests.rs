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

//! A signal and a poll reach only their own (core::notice, core::outcome):
//! a signal wakes the waiters of the notification it names and no other,
//! and a blocked call answers only its own process, under its own key.

use super::core_rule::ipc::Msg;
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{signal, wait};
use super::core_rule::rendezvous::{poll, send, Polled};
use super::core_rule::{KIND_ENDPOINT, KIND_NOTIFICATION};

const P: u32 = 1;
const K: usize = 0xA000;
const Q: u32 = 2;
const T: u32 = 11;

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, P, K, 1 << CLASS_IPC, 8);
    open(&mut h, Q, K + 1, 1 << CLASS_IPC, 8);
    join(&mut h, P, K, T);
    h
}

#[test]
fn a_signal_wakes_only_the_waiters_of_its_own_notification() {
    let mut h = world();
    make(&mut h, P, K, KIND_NOTIFICATION, 1).unwrap();
    make(&mut h, P, K, KIND_NOTIFICATION, 2).unwrap();
    assert_eq!(wait(&mut h, P, K, T, 2, true), Ok(0));
    assert!(signal(&mut h, P, K, P, 1, 1).unwrap().is_empty(), "another notification");
    assert_eq!(signal(&mut h, P, K, P, 2, 1).unwrap(), vec![T]);
}

#[test]
fn a_blocked_call_answers_only_its_own_process_and_key() {
    let mut h = world();
    make(&mut h, P, K, KIND_ENDPOINT, 1).unwrap();
    send(&mut h, P, K, T, 1, Msg::EMPTY, false, 0).unwrap();
    assert_eq!(poll(&mut h, P, K + 7, T), Polled::Cancelled, "a stale key");
    assert_eq!(poll(&mut h, Q, K + 1, T), Polled::Cancelled, "another process");
    assert_eq!(poll(&mut h, P, K, T), Polled::Pending);
}
