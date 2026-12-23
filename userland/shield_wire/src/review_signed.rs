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

//! REVIEW_SIGNED: the transactions CONFIRM will send for a held review,
//! signed now and named by their own ids, so the wallet can write them down
//! before any of them leaves. The review stays held and nothing is sent; a
//! signature is not in the answer. Field: the review id. A job; its RESULT
//! holds `from`, the account that signs, and one `signed` value for each
//! transaction in order: `id|chain|nonce|to|fee cap|wei|what|coin|amount`,
//! `what` being `approval`, `deposit` or `settle`, the fee cap in wei and
//! the amount in base units of the coin.

use alloc::format;
use alloc::string::String;

use crate::{hex, unhex};

pub const OP_REVIEW_SIGNED: u16 = 27;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SignedWhat {
    Approval,
    Deposit,
    Settle,
}

/// One `signed` value.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SignedTx {
    pub hash: [u8; 32],
    pub chain: u64,
    pub nonce: u64,
    pub to: [u8; 20],
    pub fee_cap: u128,
    pub value: u128,
    pub what: SignedWhat,
    /// ETH or NOX.
    pub coin: String,
    pub amount: u128,
}

impl SignedTx {
    pub fn line(&self) -> String {
        let what = match self.what {
            SignedWhat::Approval => "approval",
            SignedWhat::Deposit => "deposit",
            SignedWhat::Settle => "settle",
        };
        let (hash, to) = (hex(&self.hash), hex(&self.to));
        let (chain, nonce, cap, value) = (self.chain, self.nonce, self.fee_cap, self.value);
        format!("{hash}|{chain}|{nonce}|{to}|{cap}|{value}|{what}|{}|{}", self.coin, self.amount)
    }

    /// None unless every part reads and nothing follows them.
    pub fn parse(line: &str) -> Option<Self> {
        let mut p = line.split('|');
        let mut part = || p.next();
        let read = Self {
            hash: unhex(part()?)?.try_into().ok()?,
            chain: part()?.parse().ok()?,
            nonce: part()?.parse().ok()?,
            to: unhex(part()?)?.try_into().ok()?,
            fee_cap: part()?.parse().ok()?,
            value: part()?.parse().ok()?,
            what: match part()? {
                "approval" => SignedWhat::Approval,
                "deposit" => SignedWhat::Deposit,
                "settle" => SignedWhat::Settle,
                _ => return None,
            },
            coin: part().filter(|c| matches!(*c, "ETH" | "NOX")).map(String::from)?,
            amount: part()?.parse().ok()?,
        };
        p.next().is_none().then_some(read)
    }
}
