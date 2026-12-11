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

//! `OP_GET_REVIEWS`: the reviews kept for a listing, newest first, as many
//! as one answer holds. Any process may ask; every record is one this
//! machine read and checked, and the window checks each again.

use alloc::vec::Vec;

use nonos_market_proto::reviews_body;
use nonos_review::MAX_LEN;

use crate::protocol::{Request, E_INVAL, E_MSGSIZE, HDR_LEN, STATUS_LEN, TX_BUF_LEN};
use crate::reviews::{fitted, Book, PER_LISTING};
use crate::server::error::reply_status;
use crate::server::lp::read_lp_str;
use crate::server::payload::{body_slot, reply_with_body};

/// Every review of a listing fits one answer: the card counts them all.
const ROOM: usize = TX_BUF_LEN - HDR_LEN - STATUS_LEN;
const _: () = assert!(2 + PER_LISTING * (2 + MAX_LEN) <= ROOM);

pub(crate) fn handle(book: &Book, body: &[u8], req: &Request, tx: &mut [u8]) {
    let Some(listing) = read_lp_str(body) else {
        return reply_status(tx, req, E_INVAL);
    };
    let kept = book.of(listing.as_bytes());
    let records: Vec<&[u8]> = kept.iter().map(|k| &k.bytes[..]).collect();
    let Some(out) = reviews_body(&fitted(&records, ROOM)) else {
        return reply_status(tx, req, E_MSGSIZE);
    };
    let Some(slot) = body_slot(tx, out.len()) else {
        return reply_status(tx, req, E_MSGSIZE);
    };
    slot.copy_from_slice(&out);
    reply_with_body(tx, req, out.len());
}
