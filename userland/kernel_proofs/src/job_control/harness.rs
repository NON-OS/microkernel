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

use super::errnos::{ERRNO_INVAL, ERRNO_PERM};
use super::job_decide::{authorize, decode, Act, Facts, Op};

fn any_op() -> Op {
    if kani::any() {
        Op::Stop
    } else {
        Op::Continue
    }
}

fn any_facts() -> Facts {
    Facts {
        caller_tgid: kani::any(),
        parent: kani::any(),
        target_tgid: kani::any(),
        foreign: kani::any(),
        ended: kani::any(),
    }
}

/// `decode` never fails: it answers every pair of registers, and refuses
/// exactly the pids wider than 32 bits and the ops other than 1 and 2.
#[kani::proof]
fn decode_answers_every_register_pair() {
    let pid: u64 = kani::any();
    let op: u64 = kani::any();
    match decode(pid, op) {
        Ok((p, o)) => {
            assert!(pid <= u32::MAX as u64 && p as u64 == pid);
            assert!((op == 1 && o == Op::Stop) || (op == 2 && o == Op::Continue));
        }
        Err(e) => {
            assert!(e == ERRNO_INVAL);
            assert!(pid > u32::MAX as u64 || (op != 1 && op != 2));
        }
    }
}

/// `authorize` acts only on the caller's own native child in another
/// group, and only on that child's group.
#[kani::proof]
fn authorize_acts_only_on_the_callers_own_child() {
    let caller: u32 = kani::any();
    let op = any_op();
    let f = any_facts();
    match authorize(caller, op, f) {
        Ok(Act::Stop { tgid }) | Ok(Act::Continue { tgid }) => {
            assert!(caller != 0);
            assert!(f.parent == Some(caller));
            assert!(!f.foreign && !f.ended);
            assert!(tgid == f.target_tgid && tgid != 0 && tgid != f.caller_tgid);
        }
        Ok(Act::Nothing) => {
            assert!(caller != 0 && f.parent == Some(caller) && f.ended);
        }
        Err(e) => assert!(e == ERRNO_PERM),
    }
}

/// A pid that is not the caller's child gets one answer, whatever else is
/// true of it: no probe tells a live pid from a dead or missing one.
#[kani::proof]
fn every_pid_not_the_callers_child_gets_the_same_answer() {
    let caller: u32 = kani::any();
    let f = any_facts();
    kani::assume(f.parent != Some(caller));
    assert!(authorize(caller, any_op(), f) == Err(ERRNO_PERM));
}

/// The caller's own zombie child gets 0 and nothing is done.
#[kani::proof]
fn the_callers_own_zombie_child_gets_nothing() {
    let caller: u32 = kani::any();
    let mut f = any_facts();
    kani::assume(caller != 0);
    f.parent = Some(caller);
    f.ended = true;
    kani::assume(!f.foreign && f.target_tgid != 0 && f.target_tgid != f.caller_tgid);
    assert!(authorize(caller, any_op(), f) == Ok(Act::Nothing));
}
