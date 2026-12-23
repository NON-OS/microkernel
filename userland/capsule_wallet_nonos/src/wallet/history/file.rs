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

//! The sealed file: always the same length, so it says nothing of how many
//! payments it holds, bound to the address of the wallet's first account,
//! and numbered inside, so an older copy put back is noticed. Pure.

use alloc::vec;
use alloc::vec::Vec;

use nonos_seal::{open, seal, NONCE_LEN, TAG_LEN};

use super::record::{seen_in, seen_out, sent_in, sent_out, Put, Take, SEEN_LEN, SENT_LEN};
use super::seen::{Seen, SEEN_MAX};
use crate::wallet::send::sent::{Sent, SENT_MAX};

const MAGIC: [u8; 4] = *b"NXH1";
/// Its number, when it was last forgotten, the rows dropped, how many of each kind, and room to grow.
const HEAD_LEN: usize = 64;
/// Which blocks were read for token payments, a network and account each.
pub const SPANS_MAX: usize = 16;
const SPAN_LEN: usize = 8 + 20 + 8 + 8;
const SENT_AT: usize = HEAD_LEN + SPANS_MAX * SPAN_LEN;
const SEEN_AT: usize = SENT_AT + SENT_MAX * SENT_LEN;
pub const BODY_LEN: usize = SEEN_AT + SEEN_MAX * SEEN_LEN;
/// The whole file, whatever it holds.
pub const FILE_LEN: usize = MAGIC.len() + NONCE_LEN + BODY_LEN + TAG_LEN;

/// The blocks `low..=high` read for the token payments of `me` on `chain`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Span {
    pub chain: u64,
    pub me: [u8; 20],
    pub low: u64,
    pub high: u64,
}

/// What the file holds: each sent transaction and whether the publisher
/// screen sent it, the rows read, the blocks read, and the rows dropped.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Rows {
    pub sent: Vec<(Sent, bool)>,
    pub seen: Vec<Seen>,
    pub spans: Vec<Span>,
    pub dropped: u32,
    /// When the history was last forgotten, unix seconds, or 0: what the
    /// pool lists from before then is not taken up again.
    pub since: u64,
}

fn newest<T>(list: &[T], most: usize) -> &[T] {
    &list[list.len().saturating_sub(most)..]
}

/// The rows as the bytes that are sealed, numbered `number`.
pub fn body(rows: &Rows, number: u64) -> Vec<u8> {
    let (sent, seen) = (newest(&rows.sent, SENT_MAX), newest(&rows.seen, SEEN_MAX));
    let spans = newest(&rows.spans, SPANS_MAX);
    let mut out = vec![0u8; BODY_LEN];
    let mut p = Put { to: &mut out, at: 0 };
    p.n64(number);
    p.n64(rows.since);
    p.bytes(&rows.dropped.to_le_bytes());
    p.bytes(&[sent.len() as u8, seen.len() as u8, spans.len() as u8]);
    p.at = HEAD_LEN;
    for s in spans {
        p.n64(s.chain);
        p.bytes(&s.me);
        p.n64(s.low);
        p.n64(s.high);
    }
    for ((s, publisher), slot) in sent.iter().zip(out[SENT_AT..].chunks_mut(SENT_LEN)) {
        sent_out(s, *publisher, slot);
    }
    for (s, slot) in seen.iter().zip(out[SEEN_AT..].chunks_mut(SEEN_LEN)) {
        seen_out(s, slot);
    }
    out
}

fn read(body: &[u8], now_ms: i64) -> Option<(u64, Rows)> {
    let mut t = Take { from: body };
    let (number, since, dropped) = (t.n64()?, t.n64()?, u32::from_le_bytes(t.bytes()?));
    let [sent, seen, spans] = t.bytes()?.map(usize::from);
    (sent <= SENT_MAX && seen <= SEEN_MAX && spans <= SPANS_MAX).then_some(())?;
    let mut rows = Rows { dropped, since, ..Rows::default() };
    let mut t = Take { from: body.get(HEAD_LEN..SENT_AT)? };
    for _ in 0..spans {
        let s = Span { chain: t.n64()?, me: t.bytes()?, low: t.n64()?, high: t.n64()? };
        rows.spans.push(s);
    }
    for slot in body.get(SENT_AT..SEEN_AT)?.chunks(SENT_LEN).take(sent) {
        rows.sent.push(sent_in(slot, now_ms)?);
    }
    for slot in body.get(SEEN_AT..)?.chunks(SEEN_LEN).take(seen) {
        rows.seen.push(seen_in(slot)?);
    }
    Some((number, rows))
}

fn bound_to(me: &[u8; 20]) -> [u8; 24] {
    let mut aad = [0u8; 24];
    aad[..4].copy_from_slice(&MAGIC);
    aad[4..].copy_from_slice(me);
    aad
}

/// `body` sealed for the wallet of `me`. `nonce` must be drawn afresh.
pub fn sealed(key: &[u8; 32], nonce: &[u8; NONCE_LEN], me: &[u8; 20], body: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; FILE_LEN];
    out[..4].copy_from_slice(&MAGIC);
    out[4..4 + NONCE_LEN].copy_from_slice(nonce);
    match seal(key, nonce, &bound_to(me), body, &mut out[4 + NONCE_LEN..]) {
        Ok(n) if n == BODY_LEN + TAG_LEN => out,
        /* Only a body of another length, which `body` never makes. */
        _ => Vec::new(),
    }
}

/// The number and the rows of `file`, or None when it is not this wallet's
/// or was changed.
pub fn opened(key: &[u8; 32], me: &[u8; 20], file: &[u8], now_ms: i64) -> Option<(u64, Rows)> {
    let sealed = file.strip_prefix(&MAGIC)?;
    let (nonce, sealed) = sealed.split_first_chunk::<NONCE_LEN>()?;
    let mut body = vec![0u8; BODY_LEN];
    match open(key, nonce, &bound_to(me), sealed, &mut body) {
        Ok(BODY_LEN) => read(&body, now_ms),
        _ => None,
    }
}
