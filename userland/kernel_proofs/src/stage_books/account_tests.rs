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

//! Condition 4 of the second review: a dying run keeps counting against its
//! account until it is freed, so a group that kills its own threads never
//! holds more than its entries; the next call of the account pays for the
//! zeroing first. And the account itself: a token never handed out twice,
//! shared by `Arc`, and the rate of each class.

use std::sync::Arc;

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::flow::{finish, step_dying};
use super::stage::flow_call::{claim, pace};
use super::stage::flow_take::take;
use super::stage_bounds::{Class, STAGE_RATE};
use crate::syscall::microkernel::errnos::{ERRNO_AGAIN, ERRNO_NOMEM};

const USABLE: usize = 1 << 20;

#[test]
fn tokens_are_never_handed_out_twice_and_a_new_account_reads_0() {
    let a = StageAccount::open().expect("a token");
    let b = StageAccount::open().expect("a token");
    assert_ne!(b.token(), a.token());
    assert_eq!((b.charge().entries, b.charge().frames), ([0; 3], [0; 3]));
    let thread = Arc::clone(&a);
    let mut h = Host::new();
    let t = take(&mut h, 3, &thread, (Class::Open, pages(16))).expect("room");
    assert_eq!(a.charge().entries, [0, 0, 1]);
    finish(&mut h, t);
    assert_eq!(a.charge().entries, [0; 3]);
}

/// Two open entries, one killed mid-stage: a third call of the account is
/// admitted only once it has zeroed and freed the dying run itself.
#[test]
fn a_dying_run_counts_until_the_next_call_of_its_account_frees_it() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let first = take(&mut h, 10, &a, (Class::Open, pages(40))).expect("room");
    let second = take(&mut h, 11, &a, (Class::Open, pages(16))).expect("room");
    assert!(pace(&mut h, &first).is_ok());
    assert!(claim(&mut h, &first, USABLE, 0).is_ok());
    drop(h.books.make_dying(10));
    assert_eq!(a.charge().entries, [0, 0, 2]);
    assert_eq!(a.charge().frames, [0, 0, 40]);
    let other = StageAccount::open().expect("a token");
    let third =
        take(&mut h, 12, &a, (Class::Open, pages(16))).expect("its own dying run zeroed first");
    assert_eq!((h.freed(), a.charge().frames, h.pauses), (1, [0; 3], 2));
    assert_eq!(take(&mut h, 13, &a, (Class::Open, pages(16))).err(), Some(ERRNO_NOMEM));
    assert!(take(&mut h, 14, &other, (Class::Open, pages(16))).is_ok());
    finish(&mut h, second);
    finish(&mut h, third);
    assert_eq!(a.charge().entries, [0; 3]);
}

/// A dying run a CPU owns is not the call to zero: the call is ENOMEM.
#[test]
fn a_dying_run_owned_by_a_drain_leaves_the_call_enomem() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let first = take(&mut h, 10, &a, (Class::Open, pages(40))).expect("room");
    let _second = take(&mut h, 11, &a, (Class::Open, pages(16))).expect("room");
    assert!(pace(&mut h, &first).is_ok());
    assert!(claim(&mut h, &first, USABLE, 0).is_ok());
    drop(h.books.make_dying(10));
    let pick = super::stage::work::Pick::AnyDying;
    let cpu = super::stage::entry::Worker::Cpu(1);
    assert!(matches!(h.books.begin(cpu, pick), super::stage::work::Begin::Unit(_)));
    assert_eq!(take(&mut h, 12, &a, (Class::Open, pages(16))).err(), Some(ERRNO_NOMEM));
    assert_eq!(a.charge().entries, [0, 0, 2]);
}

#[test]
fn the_rate_is_eight_a_second_per_class_per_account() {
    let a = StageAccount::open().expect("a token");
    let b = StageAccount::open().expect("a token");
    for _ in 0..STAGE_RATE {
        assert!(a.pace(Class::Spawn, 5));
    }
    assert!(!a.pace(Class::Spawn, 5));
    assert!(a.pace(Class::Open, 5) && a.pace(Class::Broker, 5) && b.pace(Class::Spawn, 5));
    assert!(a.pace(Class::Spawn, 6));
    let mut h = Host::new();
    let t = take(&mut h, 3, &a, (Class::Spawn, pages(16))).expect("room");
    h.now = 6;
    for _ in 1..STAGE_RATE {
        assert!(pace(&mut h, &t).is_ok());
    }
    assert_eq!(pace(&mut h, &t), Err(ERRNO_AGAIN));
    step_dying(&mut h, 0);
    finish(&mut h, t);
}

#[test]
fn a_call_never_zeroes_the_dying_run_of_another_account() {
    let mut h = Host::new();
    let (a, b) = (StageAccount::open().expect("a token"), StageAccount::open().expect("a token"));
    let theirs = take(&mut h, 20, &b, (Class::Open, pages(40))).expect("room");
    assert!(pace(&mut h, &theirs).is_ok());
    assert!(claim(&mut h, &theirs, USABLE, 0).is_ok());
    drop(h.books.make_dying(20));
    let _first = take(&mut h, 10, &a, (Class::Open, pages(40))).expect("room");
    let _second = take(&mut h, 11, &a, (Class::Open, pages(16))).expect("room");
    assert_eq!(take(&mut h, 12, &a, (Class::Open, pages(16))).err(), Some(ERRNO_NOMEM));
    assert_eq!((h.freed(), h.pauses, b.charge().frames), (0, 0, [0, 0, 40]));
}
