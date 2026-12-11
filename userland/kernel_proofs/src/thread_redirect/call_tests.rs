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

//! The file of the system call, read as text: the thread group of the caller is
//! required, never defaulted, since group 0 is a real group whose handler a
//! caller with none would otherwise set or redirect to.

const CALL: &str = include_str!("../../../../src/process/redirect/call.rs");

#[test]
fn a_caller_with_no_group_is_refused_before_any_op() {
    let body = &CALL[CALL.find("pub fn sys_thread_redirect").expect("the call")..];
    let take = body.find("let Some(group) = group_of(caller) else").expect("group required");
    let refuse = body[take..].find("return ERRNO_INVAL;").expect("EINVAL") + take;
    let ops = body.find("match decide::op(op)").expect("the op match");
    assert!(take < refuse && refuse < ops, "the group is checked before any op");
    assert!(!CALL.contains("group_of(caller).unwrap_or"), "no default group");
}
