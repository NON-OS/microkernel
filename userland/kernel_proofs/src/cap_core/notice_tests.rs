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

//! Notifications for threads (core::notice): a wait with nothing pending
//! lists its thread, a signal names every listed thread once and unlists
//! it, and a thread that ends is unlisted.

use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::{signal, wait};
use super::core_rule::KIND_NOTIFICATION;

const P: u32 = 1;
const K: usize = 0xA000;
const T1: u32 = 11;
const T2: u32 = 12;

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, P, K, 1 << CLASS_IPC, 8);
    join(&mut h, P, K, T1);
    join(&mut h, P, K, T2);
    make(&mut h, P, K, KIND_NOTIFICATION, 1).unwrap();
    h
}

#[test]
fn a_signal_wakes_every_listed_waiter_once() {
    let mut h = world();
    assert_eq!(wait(&mut h, P, K, T1, 1, true), Ok(0));
    assert_eq!(wait(&mut h, P, K, T2, 1, true), Ok(0));
    assert_eq!(wait(&mut h, P, K, T1, 1, true), Ok(0), "listed once");
    let mut woken = signal(&mut h, P, K, P, 1, 0b101).unwrap();
    woken.sort();
    assert_eq!(woken, vec![T1, T2]);
    assert!(h.waits.via.iter().all(Option::is_none), "every waiter unlisted");
    assert_eq!(signal(&mut h, P, K, P, 1, 0b10).unwrap(), Vec::<u32>::new(), "unlisted");
    assert_eq!(wait(&mut h, P, K, T1, 1, true), Ok(0b111));
    assert_eq!(wait(&mut h, P, K, T2, 1, false), Ok(0));
}

#[test]
fn a_thread_that_ends_is_unlisted() {
    let mut h = world();
    wait(&mut h, P, K, T1, 1, true).unwrap();
    leave(&mut h, P, K, T1);
    assert!(h.waits.via.iter().all(Option::is_none));
    assert_eq!(signal(&mut h, P, K, P, 1, 1).unwrap(), Vec::<u32>::new());
}
