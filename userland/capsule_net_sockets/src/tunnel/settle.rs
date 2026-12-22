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
//! What a tunnelled stream shows its caller, from what it holds: the rules
//! An opening tunnel settling, and a tunnel breaking: the two ways its
//! link is taken down to `Link::Done`, and the one place that says so.

use nonos_libc::slice::bytes::debug_line;
use nonos_route_link::Slice;

use super::open::SLICE_MS;
use super::rules::Phase;
use super::table::{Entry, Link};
use crate::protocol::{E_NO_TRANSPORT, E_OK};
use crate::server::respond::respond_to;

const FAILED: &[u8] = b"[SOCKETS] tunnel failed: the proxy refused or lost it\n";

/// Step an opening once; answer the connect waiting on it once it settles.
pub(super) fn step(e: &mut Entry, tx: &mut [u8]) {
    let Link::Opening(opening) = &mut e.link else { return };
    let errno = match opening.step(SLICE_MS) {
        Slice::Waiting => return,
        Slice::Done => E_OK,
        Slice::Failed(_) => E_NO_TRANSPORT,
    };
    let link = core::mem::replace(&mut e.link, Link::Done);
    if let (E_OK, Link::Opening(opening)) = (errno, link) {
        e.link = Link::Open(opening.into_stream());
        e.phase = Phase::Open;
    } else {
        broken(e);
    }
    // A caller that stopped waiting before the answer came believes the
    // connect failed, so a tunnel it never heard open is ended, not kept.
    if let Some(owed) = e.owed.take() {
        let heard = respond_to(owed.ipc, owed.op, errno, owed.request_id, tx) >= 0;
        if errno == E_OK && !heard {
            e.phase = Phase::Broken;
            e.link = Link::Done;
        }
    }
}

/// Take the link down after the proxy refused or lost it.
pub(super) fn broken(e: &mut Entry) {
    debug_line(FAILED.as_ref());
    e.phase = Phase::Broken;
    e.link = Link::Done;
}
