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

//! One row as its fixed number of bytes, and back. Pure.

use super::seen::{Seen, Way};
use crate::wallet::send::sent::{Act, Did, Fate, Payee, Sent, Word};

/// A sent transaction's record, and a row that was read.
pub const SENT_LEN: usize = 224;
pub const SEEN_LEN: usize = 128;

const ACTS: [Act; 14] = [
    Act::Pay,
    Act::PayPrivately,
    Act::Withdraw,
    Act::Deposit,
    Act::Insert,
    Act::AllowPool,
    Act::AllowStaking,
    Act::Stake,
    Act::Unstake,
    Act::Publish,
    Act::Dispute,
    Act::Refund,
    Act::Settle,
    Act::Claim,
];

const WORDS: [Word; 3] = [Word::Taken, Word::Unknown, Word::Sending];

/// Bytes laid down one after another; false once they did not fit.
pub struct Put<'a> {
    pub to: &'a mut [u8],
    pub at: usize,
}

impl Put<'_> {
    pub fn bytes(&mut self, b: &[u8]) {
        if let Some(slot) = self.to.get_mut(self.at..self.at + b.len()) {
            slot.copy_from_slice(b);
        }
        self.at += b.len();
    }

    pub fn n64(&mut self, n: u64) {
        self.bytes(&n.to_le_bytes());
    }

    fn n128(&mut self, n: u128) {
        self.bytes(&n.to_le_bytes());
    }
}

/// The same bytes taken back in the same order.
pub struct Take<'a> {
    pub from: &'a [u8],
}

impl Take<'_> {
    pub fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.from.split_first_chunk::<N>()?;
        self.from = rest;
        Some(*head)
    }

    pub fn n64(&mut self) -> Option<u64> {
        self.bytes().map(u64::from_le_bytes)
    }

    fn n128(&mut self) -> Option<u128> {
        self.bytes().map(u128::from_le_bytes)
    }

    fn byte(&mut self) -> Option<u8> {
        self.bytes::<1>().map(|[b]| b)
    }
}

fn fate_out(f: Fate) -> (u8, u64) {
    match f {
        Fate::Waiting => (0, 0),
        Fate::InBlock { block, ok: false } => (1, block),
        Fate::InBlock { block, ok: true } => (2, block),
        Fate::Confirmed { ok: false } => (3, 0),
        Fate::Confirmed { ok: true } => (4, 0),
        Fate::Replaced => (5, 0),
        Fate::Dropped => (6, 0),
        Fate::NotSent => (7, 0),
    }
}

fn fate_in(kind: u8, block: u64) -> Option<Fate> {
    Some(match kind {
        0 => Fate::Waiting,
        1 | 2 => Fate::InBlock { block, ok: kind == 2 },
        3 | 4 => Fate::Confirmed { ok: kind == 4 },
        5 => Fate::Replaced,
        6 => Fate::Dropped,
        7 => Fate::NotSent,
        _ => return None,
    })
}

/// `s` in its record; `publisher` says the publisher screen sent it.
pub fn sent_out(s: &Sent, publisher: bool, to: &mut [u8]) {
    let mut p = Put { to, at: 0 };
    let word = WORDS.iter().position(|w| *w == s.word).unwrap_or(1) as u8;
    p.bytes(&[1, u8::from(publisher), word]);
    p.n64(s.chain);
    p.bytes(&s.from);
    p.n64(s.nonce);
    p.bytes(&s.hash);
    p.n64(s.at_s.unwrap_or(0));
    p.n128(s.eth_cost);
    let (asset, amount) = s.token.unwrap_or((u8::MAX, 0));
    p.bytes(&[asset]);
    p.n128(amount);
    let act = ACTS.iter().position(|a| *a == s.did.act).unwrap_or(0) as u8;
    p.bytes(&[act, s.did.asset]);
    p.n128(s.did.amount);
    p.n128(s.did.fee_cap);
    let (kind, block) = fate_out(s.fate);
    p.bytes(&[kind]);
    p.n64(block);
    match s.did.to {
        Payee::Account(a) => {
            p.bytes(&[0]);
            p.bytes(&a);
        }
        Payee::Private(head, tail) => {
            p.bytes(&[1]);
            p.bytes(&head);
            p.bytes(&tail);
            p.bytes(&[0; 3]);
        }
    }
    p.bytes(&s.signer.unwrap_or_default());
}

/// The transaction of a record, or None for bytes that are not one. Its
/// uptime clock is `now_ms`: the caller sets it from the date.
pub fn sent_in(from: &[u8], now_ms: i64) -> Option<(Sent, bool)> {
    let mut t = Take { from };
    let [1, publisher @ 0..=1, word] = t.bytes()? else { return None };
    let word = *WORDS.get(usize::from(word))?;
    let (chain, me, nonce, hash) = (t.n64()?, t.bytes()?, t.n64()?, t.bytes()?);
    let (at_s, eth_cost) = (t.n64()?, t.n128()?);
    let token = match (t.byte()?, t.n128()?) {
        (u8::MAX, _) => None,
        pair => Some(pair),
    };
    let act = *ACTS.get(usize::from(t.byte()?))?;
    let (asset, amount, fee_cap) = (t.byte()?, t.n128()?, t.n128()?);
    let fate = fate_in(t.byte()?, t.n64()?)?;
    let to = match t.byte()? {
        0 => Payee::Account(t.bytes()?),
        1 => {
            let to = Payee::Private(t.bytes()?, t.bytes()?);
            t.bytes::<3>()?;
            to
        }
        _ => return None,
    };
    let signer = Some(t.bytes()?).filter(|a| *a != [0; 20]);
    let sent = Sent {
        chain,
        from: me,
        signer,
        nonce,
        hash,
        at_ms: now_ms,
        at_s: Some(at_s),
        eth_cost,
        token,
        did: Did { act, asset, amount, to, fee_cap },
        fate,
        misses: 0,
        word,
    };
    Some((sent, publisher == 1))
}

pub fn seen_out(s: &Seen, to: &mut [u8]) {
    let mut p = Put { to, at: 0 };
    let mut other = [0u8; 20];
    let kind = match s.way {
        Way::PoolPublic(leaf) | Way::PoolPrivate(leaf) => {
            other[..8].copy_from_slice(&leaf.to_le_bytes());
            1 + u8::from(matches!(s.way, Way::PoolPrivate(_)))
        }
        Way::TokenIn(a) | Way::TokenOut(a) => {
            other = a;
            3 + u8::from(matches!(s.way, Way::TokenOut(_)))
        }
    };
    p.bytes(&[kind, s.asset]);
    p.n64(s.chain);
    p.bytes(&s.me);
    p.bytes(&other);
    p.n128(s.amount);
    p.n64(s.block);
    p.n64(s.at_s);
    p.bytes(&s.hash);
}

pub fn seen_in(from: &[u8]) -> Option<Seen> {
    let mut t = Take { from };
    let [kind, asset] = t.bytes()?;
    let (chain, me, other) = (t.n64()?, t.bytes()?, t.bytes::<20>()?);
    let leaf = u64::from_le_bytes(*other.first_chunk()?);
    let way = match kind {
        1 => Way::PoolPublic(leaf),
        2 => Way::PoolPrivate(leaf),
        3 => Way::TokenIn(other),
        4 => Way::TokenOut(other),
        _ => return None,
    };
    let (amount, block, at_s, hash) = (t.n128()?, t.n64()?, t.n64()?, t.bytes()?);
    Some(Seen { chain, me, way, asset, amount, block, at_s, hash })
}
