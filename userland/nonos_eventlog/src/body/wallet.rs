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
//! What moves in the wallet: NOX earned for work, spent, held in escrow and
//! released, or slashed.

use alloc::vec::Vec;

use super::byte_enum::byte_enum;
use crate::bytes::{Cursor, Put};
use crate::error::LogError;

byte_enum!(WalletOp { Earned = 0, Spent = 1, Escrowed = 2, Released = 3, Slashed = 4 });

/// `amount` is in the smallest unit of NOX. `counterparty` is the SHA-256 of the
/// other side public identity and `receipt` the SHA-256 of the receipt
/// that proves the movement, so a jury can ask for either by hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wallet<'a> {
    pub op: WalletOp,
    pub amount: u128,
    pub counterparty: [u8; 32],
    pub receipt: [u8; 32],
    pub memo: &'a str,
}

impl<'a> Wallet<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.u8(self.op as u8).u128(self.amount).bytes(&self.counterparty);
        p.bytes(&self.receipt).text(self.memo);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<Wallet<'a>, LogError> {
        Ok(Wallet {
            op: WalletOp::from_u8(c.u8()?)?,
            amount: c.u128()?,
            counterparty: c.array()?,
            receipt: c.array()?,
            memo: c.text()?,
        })
    }
}
