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

//! The shared object pool against one process making all it can: each may
//! hold DEFAULT_LIMIT live objects it made; one at its limit is refused
//! (Quota, EAGAIN) and leaves the pool to others; an object given away
//! still counts against its maker until it is freed.

use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, MakeError, CLASS_IPC};
use super::core_rule::quota::{limit_for, DEFAULT_LIMIT, SERVICE_LIMIT};
use super::core_rule::{Call, KIND_ENDPOINT, KIND_NOTIFICATION};

const A: u32 = 1;
const B: u32 = 2;
const KEY: usize = 0xD000;
const IPC: u64 = 1 << CLASS_IPC;

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, A, KEY, IPC, 4096);
    open(&mut h, B, KEY + 1, IPC, 8);
    h
}

#[test]
fn a_process_at_its_limit_is_refused_and_another_still_makes() {
    let mut h = world();
    for s in 1..=DEFAULT_LIMIT {
        make(&mut h, A, KEY, KIND_ENDPOINT, s).unwrap();
    }
    assert_eq!(make(&mut h, A, KEY, KIND_NOTIFICATION, DEFAULT_LIMIT + 1), Err(MakeError::Quota));
    assert!(h.tables[A as usize].slots[DEFAULT_LIMIT as usize + 1].is_none(), "nothing written");
    assert!(make(&mut h, B, KEY + 1, KIND_ENDPOINT, 1).is_ok(), "the pool is still another's");
    assert_eq!(h.quota.of(A), DEFAULT_LIMIT);
}

#[test]
fn an_object_counts_against_its_maker_until_it_is_freed() {
    let mut h = world();
    for s in 1..=DEFAULT_LIMIT {
        make(&mut h, A, KEY, KIND_ENDPOINT, s).unwrap();
    }
    // Deleting the root capability frees nothing yet: the sweep frees it
    // when A next asks.
    run(&mut h, A, KEY, Call::Delete { slot: 1 }).unwrap();
    assert!(
        make(&mut h, A, KEY, KIND_ENDPOINT, 1).is_ok(),
        "the one no capability names was freed"
    );
    assert_eq!(h.quota.of(A), DEFAULT_LIMIT);
}

#[test]
fn a_failed_make_charges_nothing() {
    let mut h = world();
    make(&mut h, A, KEY, KIND_ENDPOINT, 1).unwrap();
    assert!(make(&mut h, A, KEY, KIND_ENDPOINT, 1).is_err(), "slot occupied");
    assert_eq!(h.quota.of(A), 1);
}

const SERVICE: u32 = 3;
const REGISTER_SERVICE: u64 = 1 << 10;

/// The limit is read from the class mask, the capability word the signed
/// manifest grants: RegisterService raises it, nothing else does.
#[test]
fn a_service_gets_the_service_limit_from_its_signed_caps() {
    assert_eq!(limit_for(IPC), DEFAULT_LIMIT);
    assert_eq!(limit_for(IPC | REGISTER_SERVICE), SERVICE_LIMIT);
    assert_eq!(limit_for(!REGISTER_SERVICE), DEFAULT_LIMIT, "no other bit raises it");
}

#[test]
fn a_process_at_its_limit_leaves_the_pool_to_a_service() {
    let mut h = world();
    open(&mut h, SERVICE, KEY + 2, IPC | REGISTER_SERVICE, 4096);
    for s in 1..=DEFAULT_LIMIT {
        make(&mut h, A, KEY, KIND_ENDPOINT, s).unwrap();
    }
    assert_eq!(make(&mut h, A, KEY, KIND_ENDPOINT, DEFAULT_LIMIT + 1), Err(MakeError::Quota));
    for s in 1..=(DEFAULT_LIMIT + 10) {
        make(&mut h, SERVICE, KEY + 2, KIND_ENDPOINT, s).unwrap();
    }
    assert_eq!(h.quota.of(SERVICE), DEFAULT_LIMIT + 10, "past 64, under its own limit");
}

const DEFS: &str = include_str!("../../../../src/capabilities/types/defs.rs");

/// quota.rs names RegisterService by its bit; the catalogue must agree.
#[test]
fn the_service_bit_is_register_service() {
    assert!(DEFS.split_whitespace().collect::<String>().contains("RegisterService=1<<10,"));
}
