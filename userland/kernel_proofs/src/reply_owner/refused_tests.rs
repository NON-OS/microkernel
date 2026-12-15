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

//! A signed install refused at the ask of its place
//! (runner/install/install.rs, `finish`). The spawn claims the reply name
//! unowned, at pid 0, creates pid 9 and adopts the endpoint; a refusal
//! after that is torn down as any failed step, and the teardown of pid 9
//! gives the name back. A refusal before the adopt leaves the endpoint
//! with no owner, which no teardown takes: the program answered EBUSY
//! for every user until the machine restarted.

use super::adopt::adopt_endpoint;
use super::error::RegError;
use super::table::{claim, clear, free, left, release, teardown, ENDPOINTS, IN_USE};

const SERVICE: (&str, u32) = ("test.attack", 4954);
const REPLY: (&str, u32) = ("endpoint.test.attack.reply", 4955);
/// `Capability::IPC`, the entry requirement of an adopted reply endpoint.
const IPC: u64 = 1 << 3;
const PID: u32 = 9;

fn serial() -> std::sync::MutexGuard<'static, ()> {
    let held = IN_USE.lock().unwrap_or_else(|e| e.into_inner());
    clear();
    held
}

#[test]
fn a_refusal_after_the_adopt_leaves_no_reply_name() {
    let _serial = serial();
    assert!(free([SERVICE, REPLY]));
    assert_eq!(claim(REPLY.0, REPLY.1), Ok(()));
    assert_eq!(adopt_endpoint(REPLY.0, PID, IPC), Ok(()));
    assert_eq!(ENDPOINTS.lock()[0].caps_required, IPC);
    // The place is given back: the child is torn down unrun.
    teardown(PID, REPLY.0);
    assert_eq!(left(REPLY.0), (false, false), "no endpoint and no inbox left");
    assert!(free([SERVICE, REPLY]), "the slot is free for the next spawn");
    assert_eq!(claim(REPLY.0, REPLY.1), Ok(()), "the next spawn claims it");
}

#[test]
fn a_refusal_before_the_adopt_leaves_the_name_for_good() {
    let _serial = serial();
    assert_eq!(claim(REPLY.0, REPLY.1), Ok(()));
    teardown(PID, REPLY.0);
    assert_eq!(left(REPLY.0), (true, true), "the unowned endpoint and its inbox stay");
    assert!(!free([SERVICE, REPLY]), "the only slot is busy");
    assert_eq!(claim(REPLY.0, REPLY.1), Err(RegError::Exists), "every later spawn collides");
    // A later teardown of any pid takes nothing; pid 0 alone owns it.
    teardown(PID + 1, REPLY.0);
    assert_eq!(left(REPLY.0), (true, true));
    assert!(release(REPLY.0, 0), "the release the early failures make");
    assert!(free([SERVICE, REPLY]));
}

#[test]
fn an_adopted_name_is_not_adopted_again_or_by_pid_0() {
    let _serial = serial();
    assert_eq!(claim(REPLY.0, REPLY.1), Ok(()));
    assert_eq!(adopt_endpoint(REPLY.0, 0, IPC), Err(RegError::PermissionDenied));
    assert_eq!(adopt_endpoint(REPLY.0, PID, IPC), Ok(()));
    assert_eq!(adopt_endpoint(REPLY.0, PID + 1, IPC), Err(RegError::PermissionDenied));
    assert!(!release(REPLY.0, 0), "the early release takes no adopted name");
    teardown(PID, REPLY.0);
    assert_eq!(left(REPLY.0), (false, false));
}
