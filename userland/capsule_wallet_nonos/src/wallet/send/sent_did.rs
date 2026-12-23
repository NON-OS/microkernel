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

//! What a transaction did, as it was signed: the act, the exact amount and
//! coin, who it paid, and the most its fee can come to. Taken from what the
//! review showed, never worked out again from the bytes. Pure.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Pay,
    PayPrivately,
    Withdraw,
    Deposit,
    /// The payments waiting in the pool's queue put into its tree.
    Insert,
    /// The pool, or the staking contract, allowed to take the amount.
    AllowPool,
    AllowStaking,
    Stake,
    Unstake,
    /// A call of the publisher screen.
    Publish,
    /// An order disputed, or taken back from its escrow.
    Dispute,
    Refund,
    /// A private payment settled from the account itself.
    Settle,
    /// A payout the pool kept, claimed for the account it is for.
    Claim,
}

/// Who a transaction paid, or the contract it called.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Payee {
    Account([u8; 20]),
    /// A nox1 address by its first nine and last eight characters.
    Private([u8; 9], [u8; 8]),
}

impl Payee {
    /// The payee `typed` names, when it is a nox1 address.
    pub fn private(typed: &str) -> Option<Self> {
        let t = typed.as_bytes();
        let (head, tail) = (t.first_chunk()?, t.last_chunk()?);
        (typed.is_ascii() && typed.starts_with("nox1") && t.len() > 22)
            .then_some(Self::Private(*head, *tail))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Did {
    pub act: Act,
    /// The coin, as the send screen numbers assets, and its base units.
    pub asset: u8,
    pub amount: u128,
    pub to: Payee,
    pub fee_cap: u128,
}
