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

//! Signing by holding: a press on the review's sign button, or Enter, starts
//! a hold of what the review shows; it signs only once held for HOLD_MS.
//! Letting go, losing focus, or any change to what would be signed (a field,
//! a fee read again) ends it with nothing signed. Pure, so the proofs hold
//! every way it ends.

use alloc::vec::Vec;

use super::Draft;

/// How long the sign button must be held.
pub const HOLD_MS: u64 = 1_500;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Hold {
    since: Option<u64>,
    of: [u8; 8],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// No hold, or one that ended with nothing signed.
    Idle,
    /// Held this many thousandths of the way.
    Held(u32),
    /// Held long enough over the same transaction: sign it now.
    Sign,
}

impl Hold {
    /// A press at `now` over the transaction `of`; a press repeated while
    /// held over the same one keeps the hold it had.
    pub fn press(self, now: u64, of: [u8; 8]) -> Hold {
        match self.since {
            Some(_) if self.of == of => self,
            _ => Hold { since: Some(now), of },
        }
    }

    /// Let go: nothing signed.
    pub fn release(self) -> Hold {
        Hold::default()
    }

    pub fn holding(self) -> bool {
        self.since.is_some()
    }

    /// One look at `now`, over the transaction now shown `of`, with focus or
    /// not.
    pub fn step(self, now: u64, of: [u8; 8], focused: bool) -> (Hold, Step) {
        let Some(since) = self.since else { return (self, Step::Idle) };
        if of != self.of || !focused {
            return (Hold::default(), Step::Idle);
        }
        let held = now.saturating_sub(since);
        if held >= HOLD_MS {
            return (Hold::default(), Step::Sign);
        }
        (self, Step::Held((held * 1000 / HOLD_MS) as u32))
    }
}

/// What a transaction would sign, to eight bytes of SHA-256: every field
/// the signature covers.
pub fn of(d: &Draft) -> [u8; 8] {
    let mut b = Vec::with_capacity(160 + d.data.len());
    b.extend_from_slice(&d.chain_id.to_be_bytes());
    b.extend_from_slice(&d.nonce.to_be_bytes());
    b.extend_from_slice(&d.gas.to_be_bytes());
    b.extend_from_slice(&d.tip.to_be_bytes());
    b.extend_from_slice(&d.max_fee.to_be_bytes());
    b.extend_from_slice(&d.to);
    b.extend_from_slice(&d.value.to_be_bytes());
    b.extend_from_slice(&d.recipient);
    b.extend_from_slice(&d.amount.to_be_bytes());
    b.push(d.asset);
    b.extend_from_slice(&d.data);
    let digest = nonos_hd::sha256(&b);
    let mut out = [0u8; 8];
    out.copy_from_slice(&digest[..8]);
    out
}
