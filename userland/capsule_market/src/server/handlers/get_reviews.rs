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

//! `OP_GET_REVIEWS`: the reviews kept for a listing, the one written here
//! first, then those from other machines, newest first. Any process may
//! ask; every record is one this machine read and checked, and the window
//! checks each again. All of them fit one answer, so the card counts all.

use alloc::vec::Vec;

use nonos_market_proto::reviews_answer;
use nonos_review::MAX_LEN;

use crate::protocol::{Request, E_INVAL, E_MSGSIZE, HDR_LEN, STATUS_LEN, TX_BUF_LEN};
use crate::reviews::{Reviews, PER_LISTING};
use crate::server::error::reply_status;
use crate::server::lp::read_lp_str;
use crate::server::payload::{body_slot, reply_with_body};

/// The count written here, the count, and the largest review here and of
/// every other machine kept for one listing, each with its length.
const ROOM: usize = TX_BUF_LEN - HDR_LEN - STATUS_LEN;
const _: () = assert!(4 + (1 + PER_LISTING) * (2 + MAX_LEN) <= ROOM);

pub(crate) fn handle(reviews: &Reviews, body: &[u8], req: &Request, tx: &mut [u8]) {
    let Some(listing) = read_lp_str(body) else {
        return reply_status(tx, req, E_INVAL);
    };
    let mine: Vec<&[u8]> =
        reviews.mine.of(listing.as_bytes()).map(|k| &k.bytes[..]).into_iter().collect();
    let others: Vec<&[u8]> =
        reviews.book.of(listing.as_bytes()).iter().map(|k| &k.bytes[..]).collect();
    let Some(out) = reviews_answer(&mine, &others) else {
        return reply_status(tx, req, E_MSGSIZE);
    };
    let Some(slot) = body_slot(tx, out.len()) else {
        return reply_status(tx, req, E_MSGSIZE);
    };
    slot.copy_from_slice(&out);
    reply_with_body(tx, req, out.len());
}
