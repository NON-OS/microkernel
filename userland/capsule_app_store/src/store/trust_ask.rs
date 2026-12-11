// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Enter on an app built on this machine whose release is not vouched for
//! yet: the window asks the desktop shell (OP_ASK_TRUST_KEY) to raise the
//! prompt that trusts the developer key the listing names. The shell takes
//! the 32-byte key, one byte giving the name length, the name (1 to 64
//! printable bytes), then the `community.` listing id as the rest. `t` on
//! a listing vouched for sends the same body with OP_ASK_UNTRUST_KEY, to
//! raise the prompt that stops trusting the key.

use alloc::vec::Vec;

use super::fill_order::RECHECK_MS;
use super::listing::{Known, Listing};

pub const SHELL: &[u8] = b"desktop_shell";
pub const OP_ASK_TRUST_KEY: u16 = 0x0016;
/// Ask the shell to raise the review prompt (review_send.rs).
pub const OP_ASK_REVIEW: u16 = 0x0018;
pub const OP_ASK_UNTRUST_KEY: u16 = 0x0019;
pub const MAGIC: u32 = 0x4E44_5348;
pub const VERSION: u16 = 1;
pub const HDR_LEN: usize = 20;
/// A status reply: the header and its status word, nothing after.
pub const REPLY_LEN: usize = HDR_LEN + 4;
pub const NAME_MAX: usize = 64;
pub const ID_MAX: usize = 64;
const COMMUNITY: &[u8] = b"community.";

/// Whether Enter on `l` asks the person to trust its developer key: a
/// `community.` listing whose release was read and is not vouched for.
pub fn wants(l: &Listing) -> bool {
    l.id.starts_with(COMMUNITY) && l.known.release.is_some() && !l.known.vouched
}

/// Whether `t` on `l` asks the person to stop trusting its developer key:
/// a `community.` listing whose release reads as vouched for.
pub fn revokes(l: &Listing) -> bool {
    l.id.starts_with(COMMUNITY) && l.known.release.is_some() && l.known.vouched
}

/// The body for `l`, or None when it has no key, no printable name or an
/// id the shell would refuse.
pub fn body_of(l: &Listing) -> Option<Vec<u8>> {
    body(&l.known.detail.as_ref()?.publisher_key, &l.name, &l.id)
}

pub fn body(key: &[u8; 32], name: &[u8], id: &[u8]) -> Option<Vec<u8>> {
    let name: Vec<u8> = name.iter().copied().filter(|c| printable(*c)).take(NAME_MAX).collect();
    let len = u8::try_from(name.len()).ok().filter(|n| *n > 0)?;
    let id_ok = id.len() > COMMUNITY.len() && id.len() <= ID_MAX && id.starts_with(COMMUNITY);
    if !id_ok || !id.iter().all(|c| printable(*c) && *c != b' ') {
        return None;
    }
    Some([&key[..], &[len], &name, id].concat())
}

fn printable(c: u8) -> bool {
    (0x20..=0x7E).contains(&c)
}

/// The request frame: the shell header, then `body`.
pub fn request(op: u16, request_id: u32, body: &[u8]) -> Option<Vec<u8>> {
    let len = u32::try_from(body.len()).ok()?;
    let mut tx = Vec::with_capacity(HDR_LEN + body.len());
    tx.extend_from_slice(&MAGIC.to_le_bytes());
    tx.extend_from_slice(&VERSION.to_le_bytes());
    tx.extend_from_slice(&op.to_le_bytes());
    tx.extend_from_slice(&[0; 4]);
    tx.extend_from_slice(&request_id.to_le_bytes());
    tx.extend_from_slice(&len.to_le_bytes());
    tx.extend_from_slice(body);
    Some(tx)
}

/// The status the shell answered request `request_id` with, or None when
/// `rx` is not that answer.
pub fn answer(rx: &[u8], op: u16, request_id: u32) -> Option<i32> {
    let rx: &[u8; REPLY_LEN] = rx.try_into().ok()?;
    let at = |from: usize, to: usize| &rx[from..to];
    let header = at(0, 4) == MAGIC.to_le_bytes()
        && at(4, 6) == VERSION.to_le_bytes()
        && at(6, 8) == op.to_le_bytes()
        && at(12, 16) == request_id.to_le_bytes()
        && at(16, 20) == 4u32.to_le_bytes();
    header.then(|| i32::from_le_bytes([rx[20], rx[21], rx[22], rx[23]]))
}

/// The prompt is up: the release is read again on the recheck ticks until
/// it reads as vouched for, or with `revoke` as not (fill_order::recheck).
pub fn await_trust(k: &mut Known, revoke: bool, now_ms: u64) {
    (k.trusting, k.untrusting) = (!revoke, revoke);
    (k.rechecks, k.recheck_at) = (0, Some(now_ms + RECHECK_MS));
}
