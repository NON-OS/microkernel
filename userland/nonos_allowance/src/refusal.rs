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

//! Why the keyring refused an allowance or a spend. The rule the Lean proof
//! is about (`rule`) refuses only for a recipient or the limit; the keyring
//! also holds a spend to the chain its allowance names and the fee ceiling
//! the owner set, since the fee and the chain are signed with the payment.

use crate::rule;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The agent has no allowance.
    NoAllowance = 1,
    /// The allowance does not name the recipient.
    Recipient = 2,
    /// The payment would take the agent past its limit.
    OverLimit = 3,
    /// What it asked to sign is not a NOX transfer.
    NotTransfer = 4,
    /// The table holds as many agents as it can.
    Full = 5,
    /// An allowance names no recipient, or more than RECIPIENTS.
    Recipients = 6,
    /// The transaction is for another chain than the allowance names.
    Chain = 7,
    /// The most the transaction could pay in fees, gas times its max fee
    /// per gas, is past the fee ceiling of the allowance.
    Fee = 8,
    /// The time of the allowance has run out.
    Expired = 9,
    /// The payment pays nothing: a transfer of 0, which only costs fees.
    Nothing = 10,
}

impl Refusal {
    /// A refusal from its number on the wire.
    pub fn from_code(code: u8) -> Option<Refusal> {
        use Refusal::*;
        [
            NoAllowance,
            Recipient,
            OverLimit,
            NotTransfer,
            Full,
            Recipients,
            Chain,
            Fee,
            Expired,
            Nothing,
        ]
        .into_iter()
        .find(|r| *r as u8 == code)
    }
}

impl From<rule::Refusal> for Refusal {
    fn from(r: rule::Refusal) -> Refusal {
        match r {
            rule::Refusal::NoAllowance => Refusal::NoAllowance,
            rule::Refusal::Recipient => Refusal::Recipient,
            rule::Refusal::OverLimit => Refusal::OverLimit,
            rule::Refusal::NotTransfer => Refusal::NotTransfer,
            rule::Refusal::Full => Refusal::Full,
            rule::Refusal::Recipients => Refusal::Recipients,
        }
    }
}
