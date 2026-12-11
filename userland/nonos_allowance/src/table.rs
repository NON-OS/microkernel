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

//! Each agent allowance, and the one check a spend must pass.

use alloc::vec::Vec;

/// The most agents with an allowance at once.
pub const AGENTS: usize = 32;
/// The most recipients one allowance names.
pub const RECIPIENTS: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allowance {
    /// The agent: the hash its box and task are known by.
    pub agent: [u8; 32],
    /// The owner key the agent pays from, and the pid that owned it.
    pub key: u32,
    pub owner_pid: u32,
    /// The most it may pay in all, in the smallest unit of NOX.
    pub limit: u128,
    /// What it has paid so far; the new allowance of an owner never clears it.
    pub spent: u128,
    pub recipients: Vec<[u8; 20]>,
}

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

#[derive(Default)]
pub struct Table {
    entries: Vec<Allowance>,
}

impl Table {
    /// Sets the allowance of an agent. An agent allowed again keeps what it spent.
    pub fn allow(&mut self, mut a: Allowance) -> Result<(), Refusal> {
        if a.recipients.is_empty() || a.recipients.len() > RECIPIENTS {
            return Err(Refusal::Recipients);
        }
        let full = self.entries.len() == AGENTS;
        match self.entries.iter_mut().find(|e| e.agent == a.agent) {
            Some(e) => {
                a.spent = e.spent;
                *e = a;
            }
            None if full => return Err(Refusal::Full),
            None => {
                a.spent = 0;
                self.entries.push(a);
            }
        }
        Ok(())
    }

    /// The allowance of the agent, if it covers paying `amount` to `recipient`.
    /// Nothing is counted: a payment is charged only once it is signed.
    pub fn check(
        &self,
        agent: &[u8; 32],
        recipient: &[u8; 20],
        amount: u128,
    ) -> Result<&Allowance, Refusal> {
        let a = self.get(agent).ok_or(Refusal::NoAllowance)?;
        if !a.recipients.contains(recipient) {
            return Err(Refusal::Recipient);
        }
        match a.spent.checked_add(amount).is_some_and(|s| s <= a.limit) {
            true => Ok(a),
            false => Err(Refusal::OverLimit),
        }
    }

    /// Counts a signed payment against the limit of the agent. `check` has said
    /// it fits, so it cannot pass the limit.
    pub fn charge(&mut self, agent: &[u8; 32], amount: u128) {
        if let Some(a) = self.entries.iter_mut().find(|e| e.agent == *agent) {
            a.spent = a.spent.saturating_add(amount);
        }
    }

    pub fn get(&self, agent: &[u8; 32]) -> Option<&Allowance> {
        self.entries.iter().find(|e| e.agent == *agent)
    }
}
