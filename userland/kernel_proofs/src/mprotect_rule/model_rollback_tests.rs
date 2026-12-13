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

//! The rollback of a failed MkMmap in the model of model.rs: T1 maps a
//! zeroed page executable and rolls it back, T2 asks MkMprotect for
//! execute over it, T3 maps the page read-write and writes code there.

use super::model::{bad_reachable_from, Step, Step::*};

const ASK_X: Step = Check { exec: true, write: false };
const RX: Step = Apply { exec: true, write: false };
const RX_JUDGED: Step = Judged { exec: true, write: false };
/// MkMprotect as sys_mprotect runs, the change taken on any frame.
const PROTECT_X: &[Step] = &[Lock, ASK_X, RX, Round, Unlock];
/// As the kernel runs it: the change asks for the frame judged.
const PROTECT_X_JUDGED: &[Step] = &[Lock, ASK_X, RX_JUDGED, Round, Unlock];
/// sys_mmap as it runs: the lock from the check of the range to the end
/// of the rollback.
const FAIL_LOCKED: &[Step] = &[Lock, MapRx, Rollback, Unlock];
const REUSE_LOCKED: &[Step] = &[Lock, MapRw, Unlock, Write];
/// sys_mmap with hold_own taken out.
const FAIL_UNLOCKED: &[Step] = &[MapRx, Rollback];
const REUSE_UNLOCKED: &[Step] = &[MapRw, Write];

#[test]
fn with_the_lock_a_rolled_back_page_never_runs_written_bytes() {
    assert!(!bad_reachable_from(&[FAIL_LOCKED, PROTECT_X, REUSE_LOCKED], None));
    assert!(!bad_reachable_from(&[FAIL_LOCKED, PROTECT_X_JUDGED, REUSE_LOCKED], None));
}

#[test]
fn an_mmap_without_the_lock_lets_the_rollback_race_back() {
    assert!(bad_reachable_from(&[FAIL_UNLOCKED, PROTECT_X, REUSE_UNLOCKED], None));
    // The rollback alone let out of the lock is enough when the map that
    // follows it is unlocked too.
    let rollback_out: &[Step] = &[Lock, MapRx, Unlock, Rollback];
    assert!(bad_reachable_from(&[rollback_out, PROTECT_X, REUSE_UNLOCKED], None));
}

#[test]
fn the_frame_judged_closes_the_race_even_without_the_lock() {
    assert!(!bad_reachable_from(&[FAIL_UNLOCKED, PROTECT_X_JUDGED, REUSE_UNLOCKED], None));
}
