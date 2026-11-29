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
//! machine whose PCR 4 the release did not approve, no approval matches and
//! no session is made. Every handle opened here is flushed on every path
//! that does not hand the session on.

use super::approvals::Approvals;
use super::policy_cmd::{
    flush, get_digest, load_external, parse_digest, parse_loaded, parse_session, parse_ticket,
    policy_authorize, policy_command_code, policy_pcr, start_session, verify_signature,
};
use super::policy_digest::{a_hash, p256_name, p256_public, FLOOR_REF};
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

/// A session authorized for `cc`, which the TPM flushes once the command it
/// authorizes has run; `None` when PCR 4 holds no approved value or the TPM
/// refuses a step.
pub fn authorized(submit: &mut impl Submit, policy: &Policy, cc: u32) -> Option<u32> {
    let (r, n) = send(submit, &start_session())?;
    let session = parse_session(&r, n)?;
    let made = under(submit, policy, cc, session);
    if made.is_none() {
        let _ = send(submit, &flush(session));
    }
    made
}

fn under(submit: &mut impl Submit, policy: &Policy, cc: u32, session: u32) -> Option<u32> {
    if !ok(submit, &policy_command_code(session, cc)) || !ok(submit, &policy_pcr(session)) {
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
