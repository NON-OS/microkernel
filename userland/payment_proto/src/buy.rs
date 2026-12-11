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
//! BUY (op 22), from the wallet: a paid install on NoxWorkSettlement, bought
//! with the key of the meter. Two forms, told apart by the first byte.
//!
//!   START   0 | chain_id u64 | listing_id[32] | price u128
//!           reply: a job; its result is approve_tx[32] | buy_tx[32]
//!   CONFIRM 1 | the same fields | buy_tx[32]
//!           reply: order_id[32], or EAGAIN while the buy is unmined
//!
//! As with OPEN, the meter keeps nothing between the two: the wallet holds
//! buy_tx, and CONFIRM may be sent again. CONFIRM keeps the order it
//! answers, for OWNED (owned.rs).

use alloc::vec::Vec;

use crate::cursor::Cursor;

pub const BUY_START: u8 = 0;
pub const BUY_CONFIRM: u8 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuyStart {
    pub chain_id: u64,
    pub listing_id: [u8; 32],
    /// The price of the listing: the contract refuses to charge more.
    pub price: u128,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuyConfirm {
    pub start: BuyStart,
    pub buy_tx: [u8; 32],
}

impl BuyStart {
    fn put(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.chain_id.to_le_bytes());
        out.extend_from_slice(&self.listing_id);
        out.extend_from_slice(&self.price.to_le_bytes());
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = alloc::vec![BUY_START];
        self.put(&mut out);
        out
    }
}

impl BuyConfirm {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = alloc::vec![BUY_CONFIRM];
        self.start.put(&mut out);
        out.extend_from_slice(&self.buy_tx);
        out
    }
}

/// The body of BUY: Ok(start) or Err(confirm), or None.
pub fn parse_buy(b: &[u8]) -> Option<Result<BuyStart, BuyConfirm>> {
    let mut r = Cursor::new(b);
    let form = r.u8()?;
    let start = BuyStart { chain_id: r.u64()?, listing_id: r.fixed()?, price: r.u128()? };
    match form {
        BUY_START => r.end(Ok(start)),
        BUY_CONFIRM => {
            let buy_tx = r.fixed()?;
            r.end(Err(BuyConfirm { start, buy_tx }))
        }
        _ => None,
    }
}
