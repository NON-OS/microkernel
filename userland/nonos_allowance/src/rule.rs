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
//! The one decision a payment by an agent turns on, as a function of what it
//! turns on, so the code the keyring runs is the code the Lean proof is about
//! (verification/extraction/sweep/allowance_rule includes this file as it is):
//! the owner named the recipient, and the payment, added to what the agent
//! has already paid, neither overflows nor passes the limit.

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
}

impl Refusal {
    /// A refusal from its number on the wire.
    pub fn from_code(code: u8) -> Option<Refusal> {
        use Refusal::*;
        [NoAllowance, Recipient, OverLimit, NotTransfer, Full, Recipients]
            .into_iter()
            .find(|r| *r as u8 == code)
    }
}

pub fn admits(named: bool, spent: u128, amount: u128, limit: u128) -> Result<(), Refusal> {
    if !named {
        return Err(Refusal::Recipient);
    }
    match spent.checked_add(amount) {
        Some(total) if total <= limit => Ok(()),
        _ => Err(Refusal::OverLimit),
    }
}
