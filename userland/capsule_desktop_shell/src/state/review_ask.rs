// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! ASK_REVIEW from the Marketplace: a review the person wrote there, held
//! by the shell until a click on Post hands it to the market to sign. The
//! store cannot post a review alone, so a store that lies about what the
//! person typed is caught here: the prompt shows the words that get signed.

use alloc::vec::Vec;

use nonos_market_proto::{
    parse_write_review, reply_body, request, write_review_body, ReplyError, OP_WRITE_REVIEW,
};
use nonos_review::{listing_ok, text_ok};

pub use crate::state::trust_ask::Refusal;

pub const STARS: core::ops::RangeInclusive<u8> = 1..=5;

pub struct ReviewAsk {
    pub listing: Vec<u8>,
    pub stars: u8,
    pub text: Vec<u8>,
    /// The uptime in milliseconds the request raised the prompt at: it
    /// ignores input at first and no key approves it (consent_guard.rs).
    pub raised: i64,
}

pub fn check(from_store: bool, body: &[u8], busy: bool, now: i64) -> Result<ReviewAsk, Refusal> {
    if !from_store {
        return Err(Refusal::NotStore);
    }
    let ask = decode(body, now).ok_or(Refusal::Malformed)?;
    if busy {
        return Err(Refusal::Busy);
    }
    Ok(ask)
}

/// A listing id, one to five stars, and words the review format takes on
/// one line: what the store composes, and nothing the prompt cannot show.
pub fn decode(body: &[u8], now: i64) -> Option<ReviewAsk> {
    let (listing, stars, text) = parse_write_review(body)?;
    let one_line = !text.contains(&b'\n');
    if !listing_ok(listing) || !STARS.contains(&stars) || !text_ok(text) || !one_line {
        return None;
    }
    Some(ReviewAsk { listing: listing.to_vec(), stars, text: text.to_vec(), raised: now })
}

pub fn write_frame(ask: &ReviewAsk, request_id: u32) -> Option<Vec<u8>> {
    request(OP_WRITE_REVIEW, request_id, &write_review_body(&ask.listing, ask.stars, &ask.text)?)
}

pub fn write_status(rx: &[u8], request_id: u32) -> Option<i32> {
    match reply_body(rx, OP_WRITE_REVIEW, request_id) {
        Ok(_) => Some(0),
        Err(ReplyError::Status(status)) => Some(status),
        Err(_) => None,
    }
}
