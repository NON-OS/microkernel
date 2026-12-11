// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Marketplace asks the person to trust the developer key that signed an
//! app built on this machine (ASK_TRUST_KEY). The body is the 32-byte
//! Ed25519 key, one byte giving the length of the app name, the name (1 to
//! 64 bytes of printable ASCII), then the listing id, the rest of the body:
//! a `community.` id of at most 64 bytes of printable ASCII with no space.
//! Only the store may ask, and only while no other prompt is up.

use alloc::vec::Vec;

use nonos_market_proto::{reply_body, request, ReplyError, OP_TRUST_LOCAL, OP_UNTRUST_LOCAL};

pub const KEY_LEN: usize = 32;
pub const NAME_MAX: usize = 64;
pub const LISTING_MAX: usize = 64;
pub const COMMUNITY: &[u8] = b"community.";

/// A trust prompt waiting on the person.
pub struct TrustAsk {
    pub key: [u8; KEY_LEN],
    pub name: Vec<u8>,
    /// The uptime in milliseconds the request raised the prompt at: it
    /// ignores input at first and no key approves it (consent_guard.rs).
    pub raised: i64,
    /// The person is asked to stop trusting the key (ASK_UNTRUST_KEY), not
    /// to trust it.
    pub revoke: bool,
}

/// Why a request raises no prompt, in the order it is checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The sender is not the Marketplace.
    NotStore,
    /// The body is not a key, a name and a community listing id.
    Malformed,
    /// A prompt is already up.
    Busy,
}

/// The prompt a request raises at `now`, or why it raises none.
pub fn check(from_store: bool, body: &[u8], busy: bool, now: i64) -> Result<TrustAsk, Refusal> {
    if !from_store {
        return Err(Refusal::NotStore);
    }
    let ask = decode(body, now).ok_or(Refusal::Malformed)?;
    if busy {
        return Err(Refusal::Busy);
    }
    Ok(ask)
}

/// The key and the name of a well formed body.
pub fn decode(body: &[u8], now: i64) -> Option<TrustAsk> {
    let (key, rest) = body.split_first_chunk::<KEY_LEN>()?;
    let (&len, rest) = rest.split_first()?;
    let len = usize::from(len);
    if len == 0 || len > NAME_MAX || rest.len() < len {
        return None;
    }
    let (name, listing) = rest.split_at(len);
    if !printable(name) || !community(listing) {
        return None;
    }
    Some(TrustAsk { key: *key, name: name.to_vec(), raised: now, revoke: false })
}

fn printable(text: &[u8]) -> bool {
    text.iter().all(|c| (0x20..=0x7E).contains(c))
}

fn community(id: &[u8]) -> bool {
    id.len() > COMMUNITY.len()
        && id.len() <= LISTING_MAX
        && id.starts_with(COMMUNITY)
        && printable(id)
        && !id.contains(&b' ')
}

/// The market op an answer sends: OP_TRUST_LOCAL, or OP_UNTRUST_LOCAL when
/// the person stops trusting the key.
pub fn market_op(revoke: bool) -> u16 {
    if revoke {
        OP_UNTRUST_LOCAL
    } else {
        OP_TRUST_LOCAL
    }
}

/// The market request that trusts `key`, or stops trusting it: the key its
/// body.
pub fn trust_frame(key: &[u8; KEY_LEN], revoke: bool, request_id: u32) -> Option<Vec<u8>> {
    request(market_op(revoke), request_id, key)
}

/// The status the market answered `rx` with, or None when `rx` is not its
/// answer to this request.
pub fn trust_status(rx: &[u8], revoke: bool, request_id: u32) -> Option<i32> {
    match reply_body(rx, market_op(revoke), request_id) {
        Ok(_) => Some(0),
        Err(ReplyError::Status(status)) => Some(status),
        Err(_) => None,
    }
}
