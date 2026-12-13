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

//! The model of model.rs run over the races the lock of the address space
//! closes: the locked order the kernel takes finds no bad state, and each
//! mutant that drops part of it finds one.

use super::model::{bad_reachable, Step, Step::*};

const RX: Step = Apply { exec: true, write: false };
const R: Step = Apply { exec: false, write: false };
const RW: Step = Apply { exec: false, write: true };
const ASK_X: Step = Check { exec: true, write: false };
const ASK_R: Step = Check { exec: false, write: false };
const ASK_W: Step = Check { exec: false, write: true };
const CODE: (bool, bool) = (true, false);

/// MkMprotect as sys_mprotect runs: the lock held from the check to the end
/// of the round.
const PROTECT_X: &[Step] = &[Lock, ASK_X, RX, Round, Unlock];
/// MkMunmap under the lock, then MkMmap fixed read-write and a write.
const REUSE: &[Step] = &[Lock, Unmap, Unlock, MapRw, Write];

#[test]
fn with_the_lock_written_bytes_never_become_runnable() {
    assert!(!bad_reachable(&[PROTECT_X, REUSE], CODE));
    let to_data: &[Step] = &[Lock, ASK_R, R, Round, Unlock];
    let to_rw: &[Step] = &[Lock, ASK_W, RW, Round, Unlock];
    assert!(!bad_reachable(&[to_data, to_rw, &[Write]], CODE));
    assert!(!bad_reachable(&[PROTECT_X, to_data, REUSE], CODE));
}

#[test]
fn without_the_lock_the_executable_race_is_found() {
    let protect: &[Step] = &[ASK_X, RX, Round];
    let reuse: &[Step] = &[Unmap, MapRw, Write];
    assert!(bad_reachable(&[protect, reuse], CODE));
}

#[test]
fn a_munmap_that_skips_the_lock_lets_the_race_back() {
    let reuse: &[Step] = &[Unmap, MapRw, Write];
    assert!(bad_reachable(&[PROTECT_X, reuse], CODE));
}

#[test]
fn letting_the_lock_go_before_the_round_leaves_code_runnable_on_another_cpu() {
    let early: &[Step] = &[Lock, ASK_R, R, Unlock, Round];
    let to_rw: &[Step] = &[Lock, ASK_W, RW, Round, Unlock];
    assert!(bad_reachable(&[early, to_rw, &[Write]], CODE));
}

#[test]
fn a_change_without_its_check_gains_execute() {
    let data = (false, true);
    assert!(bad_reachable(&[&[Write], &[Lock, RX, Round, Unlock]], data));
    assert!(!bad_reachable(&[&[Write], PROTECT_X], data), "the check refuses it");
}
