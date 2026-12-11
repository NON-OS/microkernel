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

//! `MkWorkbenchConsent`: the desktop shell asks the person for a workbench
//! widening. The kernel shows the change and a code on its own strip at the
//! bottom of the screen; the person types the code back, and only then does
//! `apply` make the change the strip showed. The kernel answers only the
//! process owning the `desktop_shell` endpoint, and EPERMs everyone else.

use crate::syscall::{call_raw, N_MK_WORKBENCH_CONSENT};

const ASK_CREATE: u64 = 1;
const ASK_GRANT: u64 = 2;
const ASK_ALLOW: u64 = 3;
const ASK_CRED: u64 = 4;
const APPLY: u64 = 5;
const WITHDRAW: u64 = 6;

/// An ask standing for the answer of the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsentTicket(pub u64);

/// How an ask stands, from `apply`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsentAnswer {
    /// Approved and made. For a new workbench, its id; 0 otherwise.
    Done(u64),
    /// The person has not answered yet: ask again later.
    Waiting,
    /// They declined, typed a wrong code, or let it run out.
    Declined,
}

fn call(op: u64, a: u64, b: u64, c: u64) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_WORKBENCH_CONSENT, [op, a, b, c, 0, 0]) }
}

fn ticket(rc: i64) -> Result<ConsentTicket, i64> {
    if rc < 0 {
        Err(rc)
    } else {
        Ok(ConsentTicket(rc as u64))
    }
}

/// Ask to make a workbench. Err holds the negative errno: EBUSY while
/// another ask stands, EAGAIN while the wait after a voided ask runs,
/// ENODEV when the kernel cannot show a code no capsule can read (a display
/// driver holds the screen), EINVAL for a change the workbench rules
/// would refuse.
pub fn mk_ask_workbench_create() -> Result<ConsentTicket, i64> {
    ticket(call(ASK_CREATE, 0, 0, 0))
}

/// Ask to grant workbench `id` the capabilities in `grants`.
pub fn mk_ask_workbench_grant(id: u64, grants: u64) -> Result<ConsentTicket, i64> {
    ticket(call(ASK_GRANT, id, grants, 0))
}

/// Ask to let workbench `id` members reach `port`.
pub fn mk_ask_workbench_allow(id: u64, port: u32) -> Result<ConsentTicket, i64> {
    ticket(call(ASK_ALLOW, id, u64::from(port), 0))
}

/// Ask to let workbench `id` members use a forge credential for `host`,
/// a DNS name of 1 to 253 bytes; case does not matter.
pub fn mk_ask_workbench_cred(id: u64, host: &[u8]) -> Result<ConsentTicket, i64> {
    ticket(call(ASK_CRED, id, host.as_ptr() as u64, host.len() as u64))
}

/// How the ask `t` stands; once answered, the answer is final and the
/// ticket spent. An approval must be applied within ten seconds of the
/// person giving it. Err holds the negative errno: ENOENT once the ask has
/// lapsed or is not that of this caller, ESTALE when the workbench was paused or
/// revoked after the person was asked.
pub fn mk_workbench_consent_apply(t: ConsentTicket) -> Result<ConsentAnswer, i64> {
    const EINPROGRESS: i64 = -115;
    const EACCES: i64 = -13;
    match call(APPLY, t.0, 0, 0) {
        rc if rc >= 0 => Ok(ConsentAnswer::Done(rc as u64)),
        EINPROGRESS => Ok(ConsentAnswer::Waiting),
        EACCES => Ok(ConsentAnswer::Declined),
        rc => Err(rc),
    }
}

/// Take the ask `t` back; the strip goes. Like a decline, it makes the
/// next ask wait.
pub fn mk_workbench_consent_withdraw(t: ConsentTicket) -> Result<(), i64> {
    match call(WITHDRAW, t.0, 0, 0) {
        rc if rc < 0 => Err(rc),
        _ => Ok(()),
    }
}
