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
//! OP_GET_REBUILT: whether bonded machines rebuilt the package of a release
//! to its exact bytes, from the readings of the work cache; what is missing
//! is queued for the chain and answered Unread until it is read. The body is
//! that of INSTALL_READY, whose chain the registry is read on, or else the
//! chain the listing is sold on. The anchors count as the signed catalogue
//! names them; `reproduced` is true only for the bytes rebuilt from one.

use super::install_ready::find_release::find_release;
use super::install_ready::parse_ready::parse_ready;
use crate::bonds::Bonds;
use crate::clock::now_ms;
use crate::protocol::{Request, E_INVAL, E_MSGSIZE, E_NODATA};
use crate::server::error::reply_status;
use crate::server::payload::{body_slot, reply_with_body};
use crate::store::Store;

pub(crate) fn handle(store: &Store, bonds: &mut Bonds, body: &[u8], req: &Request, tx: &mut [u8]) {
    let Some((listing_id, release_id, chain)) = parse_ready(body) else {
        return reply_status(tx, req, E_INVAL);
    };
    let Some(accepted) = store.holding(listing_id) else {
        return reply_status(tx, req, E_NODATA);
    };
    let Some((at, _, release)) = find_release(&accepted.index, listing_id, release_id) else {
        return reply_status(tx, req, E_NODATA);
    };
    let sold_on = accepted.index.entries.get(at).map_or(0, |e| e.token.chain_id);
    let said = bonds.work.rebuilt_release(release, chain.unwrap_or(sold_on), now_ms() / 1000);
    let Some(slot) = body_slot(tx, 1) else { return reply_status(tx, req, E_MSGSIZE) };
    slot.copy_from_slice(&[said.byte()]);
    reply_with_body(tx, req, 1);
}
