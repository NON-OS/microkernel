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

//! A pid handed to a new process starts with no objects counted against
//! it, and an object its old holder made, freed later, takes nothing off
//! the count of the new holder (core::quota::Quota::forget, at open and close).

use super::core_rule::life::{close, open, Held};
use super::core_rule::make::{make, MakeError, CLASS_IPC};
use super::core_rule::quota::{Quota, DEFAULT_LIMIT};
use super::core_rule::KIND_ENDPOINT;

const A: u32 = 1;
const KEY: usize = 0xD100;
const IPC: u64 = 1 << CLASS_IPC;

#[test]
fn a_reused_pid_makes_its_full_limit() {
    let mut h = Held::new(0, 0);
    open(&mut h, A, KEY, IPC, 4096);
    for s in 1..=DEFAULT_LIMIT {
        make(&mut h, A, KEY, KIND_ENDPOINT, s).unwrap();
    }
    assert_eq!(make(&mut h, A, KEY, KIND_ENDPOINT, DEFAULT_LIMIT + 1), Err(MakeError::Quota));
    close(&mut h, A, KEY);
    assert_eq!(h.quota.of(A), 0, "the exit leaves nothing counted");
    open(&mut h, A, KEY + 1, IPC, 4096);
    for s in 1..=DEFAULT_LIMIT {
        make(&mut h, A, KEY + 1, KIND_ENDPOINT, s).unwrap();
    }
    assert_eq!(h.quota.of(A), DEFAULT_LIMIT);
}

#[test]
fn an_old_object_freed_late_leaves_the_new_count_alone() {
    let mut q = Quota::new();
    for i in 0..10 {
        q.charge(A, i);
    }
    q.charge(A + 1, 10);
    q.forget(A);
    assert_eq!(q.of(A), 0);
    q.charge(A, 11);
    for i in 0..10 {
        q.release(i);
    }
    assert_eq!(q.of(A), 1, "an old object's free took off the new holder's count");
    q.release(10);
    assert_eq!(q.of(A + 1), 0, "another maker's count still falls");
    q.release(11);
    assert_eq!(q.of(A), 0);
}

#[test]
fn forget_of_an_unknown_pid_changes_nothing() {
    let mut q = Quota::new();
    q.charge(A, 0);
    q.forget(900);
    assert_eq!(q.of(A), 1);
    q.release(0);
    assert_eq!(q.of(A), 0);
}
