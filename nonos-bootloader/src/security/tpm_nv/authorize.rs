// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A policy session that satisfies the pair's authPolicy for one command:
//! PolicyCommandCode, PolicyPCR over PCR 4 as it stands, then PolicyAuthorize
//! of that digest by the release key, whose signature the TPM checks. On a
//! machine whose PCR 4 the release did not approve, a start it approved for
//! any machine is tried (start.rs), and without that no session is made.
//! Every handle opened here is flushed on every path that does not hand the
//! session on.

extern crate alloc;

use alloc::vec::Vec;

use super::approvals::Approvals;
use super::floor_cmd::succeeded;
use super::policy_cmd::{
    flush, get_digest, load_external, parse_digest, parse_loaded, parse_session, parse_ticket,
    policy_authorize, policy_command_code, policy_pcr, start_session, verify_signature,
};
use super::policy_digest::{a_hash, p256_name, p256_public, FLOOR_REF};
use super::start::{policy_nv_written, start_policy};
use super::submit::{send, Submit};
use super::wire::checked;

/// The release policy key and the release's approvals.
#[derive(Clone, Copy, Debug)]
pub struct Policy {
    pub key_x: [u8; 32],
    pub key_y: [u8; 32],
    pub approvals: Approvals,
}

impl Policy {
    pub fn key_name(&self) -> [u8; 34] {
        p256_name(&self.key_x, &self.key_y)
    }
}

fn ok(submit: &mut impl Submit, cmd: &[u8]) -> bool {
    send(submit, cmd).is_some_and(|(r, n)| checked(&r, n).is_some())
}

/// A session authorized for `cc` on an index `written` before or not, which
/// the TPM flushes once the command it authorizes has run; `None` when nothing
/// approved holds here or the TPM refuses a step. The approval of this boot
/// path comes first, then a start (start.rs). A command the TPM refuses
/// leaves the session open, so it is sent through [`ran_under`].
pub fn authorized(
    submit: &mut impl Submit,
    policy: &Policy,
    cc: u32,
    written: bool,
) -> Option<u32> {
    session_for(submit, policy, cc, policy_pcr).or_else(|| {
        policy.approvals.find(cc, &start_policy(cc, written)?)?;
        session_for(submit, policy, cc, |session| policy_nv_written(session, written))
    })
}

/// Whether the TPM carried out `cmd`, authorized by `session`. A refused
/// command keeps the session, and a TPM may hold as few as three.
pub fn ran_under(submit: &mut impl Submit, session: u32, cmd: &[u8]) -> bool {
    let done = send(submit, cmd).is_some_and(|(r, n)| succeeded(&r, n));
    if !done {
        let _ = send(submit, &flush(session));
    }
    done
}

/// `asks`: what the approved policy asks beside the command code.
fn session_for(
    submit: &mut impl Submit,
    policy: &Policy,
    cc: u32,
    asks: impl Fn(u32) -> Vec<u8>,
) -> Option<u32> {
    let (r, n) = send(submit, &start_session())?;
    let session = parse_session(&r, n)?;
    let made = under(submit, policy, cc, &asks(session), session);
    if made.is_none() {
        let _ = send(submit, &flush(session));
    }
    made
}

fn under(
    submit: &mut impl Submit,
    policy: &Policy,
    cc: u32,
    asks: &[u8],
    session: u32,
) -> Option<u32> {
    if !ok(submit, &policy_command_code(session, cc)) || !ok(submit, asks) {
        return None;
    }
    let (r, n) = send(submit, &get_digest(session))?;
    let approved = parse_digest(&r, n)?;
    let approval = policy.approvals.find(cc, &approved)?;
    let (r, n) = send(submit, &load_external(&p256_public(&policy.key_x, &policy.key_y)))?;
    let (key, name) = parse_loaded(&r, n)?;
    let ticket = if name[..] == policy.key_name()[..] {
        send(submit, &verify_signature(key, &a_hash(&approved), &approval.r, &approval.s))
            .and_then(|(r, n)| parse_ticket(&r, n))
    } else {
        None
    };
    let _ = send(submit, &flush(key));
    let ticket = ticket?;
    ok(submit, &policy_authorize(session, &approved, FLOOR_REF, &name, &ticket)).then_some(session)
}
