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
use super::job_decide::{authorize, decode, Act, Facts, Op, OP_CONTINUE, OP_STOP};

const CALLER: u32 = 40;
const CALLER_GROUP: u32 = 40;
const CHILD: u32 = 41;

/// The caller's own live native child, in a group of its own.
fn child() -> Facts {
    Facts {
        caller_tgid: CALLER_GROUP,
        parent: Some(CALLER),
        target_tgid: CHILD,
        foreign: false,
        ended: false,
    }
}

#[test]
fn a_pid_wider_than_32_bits_is_refused_not_cut_down() {
    assert_eq!(decode(1 << 32, OP_STOP), Err(ERRNO_INVAL));
    assert_eq!(decode((1 << 32) + CHILD as u64, OP_STOP), Err(ERRNO_INVAL));
    assert_eq!(decode(u64::MAX, OP_CONTINUE), Err(ERRNO_INVAL));
    assert_eq!(decode(u32::MAX as u64, OP_STOP), Ok((u32::MAX, Op::Stop)));
    assert_eq!(decode(0, OP_STOP), Ok((0, Op::Stop)));
}

#[test]
fn only_ops_one_and_two_are_read() {
    assert_eq!(decode(CHILD as u64, OP_STOP), Ok((CHILD, Op::Stop)));
    assert_eq!(decode(CHILD as u64, OP_CONTINUE), Ok((CHILD, Op::Continue)));
    for op in [0, 3, 4, 255, 1 << 32, (1 << 32) + 1, u64::MAX] {
        assert_eq!(decode(CHILD as u64, op), Err(ERRNO_INVAL), "op {op}");
    }
}

#[test]
fn the_callers_own_child_is_stopped_and_continued_as_a_group() {
    assert_eq!(authorize(CALLER, Op::Stop, child()), Ok(Act::Stop { tgid: CHILD }));
    assert_eq!(authorize(CALLER, Op::Continue, child()), Ok(Act::Continue { tgid: CHILD }));
}

#[test]
fn a_pid_that_never_existed_was_reaped_or_is_anothers_gets_one_answer() {
    let never = Facts { parent: None, target_tgid: 0, ended: true, ..child() };
    let reaped = Facts { parent: None, target_tgid: 0, ended: true, ..child() };
    let anothers = Facts { parent: Some(CALLER + 100), ..child() };
    let anothers_zombie = Facts { parent: Some(CALLER + 100), ended: true, ..child() };
    let init_child = Facts { parent: Some(1), ..child() };
    for (name, facts) in [
        ("never existed", never),
        ("reaped", reaped),
        ("another's", anothers),
        ("another's zombie", anothers_zombie),
        ("pid 1's", init_child),
    ] {
        for op in [Op::Stop, Op::Continue] {
            assert_eq!(authorize(CALLER, op, facts), Err(ERRNO_PERM), "{name}");
        }
    }
}

#[test]
fn the_callers_own_zombie_child_gets_zero_and_nothing_is_done() {
    let zombie = Facts { ended: true, ..child() };
    assert_eq!(authorize(CALLER, Op::Stop, zombie), Ok(Act::Nothing));
    assert_eq!(authorize(CALLER, Op::Continue, zombie), Ok(Act::Nothing));
}

#[test]
fn a_thread_of_the_callers_own_group_is_refused() {
    // A thread's parent is the thread that made it; stopping it would stop
    // the caller's own group, and the caller with it, for good.
    let sibling = Facts { target_tgid: CALLER_GROUP, ..child() };
    assert_eq!(authorize(CALLER, Op::Stop, sibling), Err(ERRNO_PERM));
    assert_eq!(authorize(CALLER, Op::Continue, sibling), Err(ERRNO_PERM));
}

#[test]
fn a_foreign_guest_is_left_to_its_supervisor() {
    let guest = Facts { foreign: true, ..child() };
    assert_eq!(authorize(CALLER, Op::Stop, guest), Err(ERRNO_PERM));
    assert_eq!(authorize(CALLER, Op::Continue, guest), Err(ERRNO_PERM));
}

#[test]
fn no_caller_and_no_group_are_refused() {
    let kernel_child = Facts { parent: Some(0), ..child() };
    assert_eq!(authorize(0, Op::Stop, kernel_child), Err(ERRNO_PERM));
    let groupless = Facts { target_tgid: 0, ..child() };
    assert_eq!(authorize(CALLER, Op::Stop, groupless), Err(ERRNO_PERM));
}

#[test]
fn the_parent_check_comes_before_what_the_target_is() {
    // Whatever else is true of a pid that is not the caller's child, the
    // answer is the same: nothing about it leaks.
    for foreign in [false, true] {
        for ended in [false, true] {
            for tgid in [0, CALLER_GROUP, CHILD] {
                let f = Facts {
                    parent: Some(CALLER + 1),
                    target_tgid: tgid,
                    foreign,
                    ended,
                    ..child()
                };
                assert_eq!(authorize(CALLER, Op::Stop, f), Err(ERRNO_PERM));
            }
        }
    }
}
