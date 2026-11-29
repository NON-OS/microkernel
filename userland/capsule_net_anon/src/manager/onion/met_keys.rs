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

//! The hop keys a RENDEZVOUS2 gives a lookup: hs-ntor finished.

use crate::onion::cells::rendezvous2;
use crate::onion::hs_ntor::{rend_keys, HOP_KEY_BYTES};
use crate::trace;

use super::job::OnionJob;

/// The keys of the service's hop, `Ok(None)` for a body that is no
/// RENDEZVOUS2 this lookup can read (ignored, as a reply nobody asked for),
/// or the END reason that fails the lookup.
pub(super) fn keys(job: &OnionJob, body: &[u8]) -> Result<Option<[u8; HOP_KEY_BYTES]>, u8> {
    let (Some((server, server_auth)), Some(ephemeral), Some(point)) =
        (rendezvous2(body), job.ephemeral.as_ref(), job.introduced.as_ref())
    else {
        return Ok(None);
    };
    let (Ok(dh_yx), Ok(dh_bx)) = (ephemeral.shared(&server), ephemeral.shared(&point.enc_key))
    else {
        return Err(super::directory::REASON_RESOLVEFAILED);
    };
    let (auth, enc, client) = (&point.auth_key, &point.enc_key, &ephemeral.public);
    match rend_keys(&dh_yx, &dh_bx, auth, enc, client, &server, &server_auth) {
        Some(keys) => Ok(Some(keys)),
        None => {
            trace::say(b"onion rendezvous handshake did not verify");
            Err(1)
        }
    }
}
