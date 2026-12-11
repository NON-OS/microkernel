// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `OP_SHARE_REVIEWS`: the reviews written here, a page at a time, taken
//! only by the City, which carries them to the machines it meets. They
//! are already public once carried; no other app needs to enumerate them.

use nonos_market_proto::{parse_share_ask, share_answer};

use crate::protocol::{Request, E_INVAL, E_MSGSIZE, E_STALE, HDR_LEN, STATUS_LEN, TX_BUF_LEN};
use nonos_review::MAX_LEN;

use crate::reviews::{from_only, page, Pool, Reviews, HEAD};
use crate::server::error::reply_status;
use crate::server::handlers::put_review::city_pid;
use crate::server::payload::{body_slot, reply_with_body};

const ROOM: usize = TX_BUF_LEN - HDR_LEN - STATUS_LEN;
// Every page holds at least one record, so the City always gets further.
const _: () = assert!(HEAD + 2 + MAX_LEN <= ROOM);

pub(crate) fn handle(reviews: &Reviews, sender: u32, body: &[u8], req: &Request, tx: &mut [u8]) {
    if let Err(no) = from_only(sender, city_pid()) {
        return reply_status(tx, req, no);
    }
    let Some(from) = parse_share_ask(body) else { return reply_status(tx, req, E_INVAL) };
    if !reviews.mine.loaded() {
        return reply_status(tx, req, E_STALE);
    }
    let records = reviews.mine.records();
    let shown = page(&records, usize::from(from), ROOM);
    let Some(out) = share_answer(records.len(), &shown) else {
        return reply_status(tx, req, E_MSGSIZE);
    };
    let Some(slot) = body_slot(tx, out.len()) else { return reply_status(tx, req, E_MSGSIZE) };
    slot.copy_from_slice(&out);
    reply_with_body(tx, req, out.len());
}
