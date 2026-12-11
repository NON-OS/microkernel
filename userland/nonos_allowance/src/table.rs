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

use crate::rule::admits;
pub use crate::rule::Refusal;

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
        admits(a.recipients.contains(recipient), a.spent, amount, a.limit).map(|()| a)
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
