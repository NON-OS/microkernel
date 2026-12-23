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

//! What a request is let through to its handler as: the gates asked of it
//! as sent, of each link on its way and of it again over the paths those
//! links lead to. Pure over the gates, so the host proofs can watch what
//! each is asked.

use alloc::vec::Vec;

use super::link_walk::walk;
use crate::protocol::{encode_response, Request, EACCES, ENAMETOOLONG, HDR_LEN, OP_STAT};
use crate::store::{OneRoot, Store};

/// The payload `req` reaches its handler with, None for its own, or the
/// reply that refuses it. `refused` is the four gates (gates.rs), told
/// whether the request met a link; `caller` the process the request acts
/// for, as the handlers read it; `root` the one root of the request, which
/// the gates read too.
pub fn admit(
    store: &Store,
    req: &Request<'_>,
    refused: impl Fn(&Request<'_>, bool) -> Option<Vec<u8>>,
    caller: impl FnOnce() -> Result<u32, i32>,
    root: &OneRoot<'_>,
) -> Result<Option<Vec<u8>>, Vec<u8>> {
    // As sent first, so a path the tool gate hides is ENOENT whether or
    // not a link stands there, and no link is looked up for it.
    if let Some(reply) = refused(req, false) {
        return Err(reply);
    }
    let gate = |path: &str| hop(req, path, |r: &Request<'_>| refused(r, true));
    let walked = walk(store, req, caller, root, gate)
        .map_err(|errno| encode_response(req.op, req.flags, req.request_id, errno, &[]))?;
    // A request that met a link is held to the root of its caller as sent
    // and as landed, sender 0 too.
    if walked.met {
        if let Some(reply) = refused(req, true) {
            return Err(reply);
        }
    }
    if let Some(payload) = &walked.led {
        if let Some(reply) = refused(&Request { payload, ..*req }, true) {
            return Err(reply);
        }
    }
    Ok(walked.led)
}

/// The errno the gates answer a stat of the link at `path` by the caller of
/// `req`, or None: a link is passed through only by one who may look at it.
pub fn hop(
    req: &Request<'_>,
    path: &str,
    refused: impl Fn(&Request<'_>) -> Option<Vec<u8>>,
) -> Option<i32> {
    let pid = req.payload.get(..4).unwrap_or(&[]);
    let Ok(len) = u8::try_from(path.len()) else { return Some(ENAMETOOLONG) };
    let payload = [pid, &[len], path.as_bytes()].concat();
    let stat = Request { op: OP_STAT, flags: 0, request_id: req.request_id, payload: &payload };
    refused(&stat).map(|reply| {
        let status = reply.get(HDR_LEN..HDR_LEN + 4).and_then(|b| b.try_into().ok());
        status.map_or(EACCES, i32::from_le_bytes)
    })
}
