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

//! `OP_PUT_REVIEW`: an NRV1 review read from another machine. Taken only
//! from the City, which carries reviews over the Agora; from any other
//! sender it is refused with `E_PERM`. A review is read and checked whole,
//! kept only for a release the market lists, and the reviews kept are
//! written to the disk again.

use nonos_libc::slice::service::service_lookup_into;
use nonos_market_proto::REVIEW_PEER;

use crate::protocol::Request;
use crate::reviews::{from_only, save, status, Reviews, PEERS};
use crate::server::error::reply_status;
use crate::store::Store;

pub(crate) fn city_pid() -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(REVIEW_PEER, Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0).then_some(pid)
}

pub(crate) fn handle(
    store: &Store,
    reviews: &mut Reviews,
    sender: u32,
    body: &[u8],
    req: &Request,
    tx: &mut [u8],
) {
    if let Err(no) = from_only(sender, city_pid()) {
        return reply_status(tx, req, no);
    }
    let put = reviews.book.put(body, |listing, package| store.lists_release(listing, package));
    // Kept this boot even when the disk refuses: the next put writes it again.
    let put = put.map(|()| {
        let _ = save(&reviews.book, &PEERS);
    });
    reply_status(tx, req, status(put));
}
