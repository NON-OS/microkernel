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

//! pidfd_open checks its flags, then its number, then what the number names,
//! and opens a zombie as Linux does, since its task is not yet reaped.

use crate::linux::abi::errno::{EINVAL, ESRCH};
use crate::linux::call::pidfd::life::Life;
use crate::linux::call::pidfd::open_rule::{admit, names_a_pid, Found, PIDFD_NONBLOCK};

const RUNNING: Found = Found::Leader(Life::Running);
/// PIDFD_THREAD, from Linux 6.9: unknown to the 6.1 this personality claims.
const PIDFD_THREAD: u32 = 0o200;

#[test]
fn a_running_process_opens_blocking_or_not() {
    assert_eq!(admit(7, 0, RUNNING), Ok((false, false)));
    assert_eq!(admit(7, PIDFD_NONBLOCK, RUNNING), Ok((true, false)));
}

#[test]
fn a_zombie_opens_already_ended_and_a_reaped_process_is_esrch() {
    assert_eq!(admit(7, 0, Found::Leader(Life::Ended)), Ok((false, true)));
    assert_eq!(admit(7, 0, Found::Leader(Life::Gone)), Err(ESRCH));
    assert_eq!(admit(7, 0, Found::Nowhere), Err(ESRCH));
}

#[test]
fn a_thread_that_leads_no_group_is_einval() {
    assert_eq!(admit(7, 0, Found::Thread), Err(EINVAL));
}

#[test]
fn bad_flags_and_numbers_are_einval_before_any_lookup() {
    for flags in [PIDFD_THREAD, 1, u32::MAX] {
        assert_eq!(admit(7, flags, RUNNING), Err(EINVAL), "flags {flags:#o}");
        assert!(!names_a_pid(7, flags), "never translated, so never ESRCH");
    }
    for pid in [0, -1, i32::MIN] {
        assert_eq!(admit(pid, 0, Found::Nowhere), Err(EINVAL), "pid {pid}");
        assert!(!names_a_pid(pid, 0));
    }
    assert!(names_a_pid(1, PIDFD_NONBLOCK));
}
