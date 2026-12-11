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

use crate::ask::Ask;
pub use crate::refusal::Refusal;
use crate::rule::admits;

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
    /// The chain id its payments must be for.
    pub chain: u64,
    /// The most all its payments may pay in fees together, each payment
    /// fee counted as its gas times its max fee per gas, in the chain
    /// smallest unit.
    pub max_fee: u128,
    /// The most it may pay in all, in the smallest unit of NOX.
    pub limit: u128,
    /// What it has paid so far; the new allowance of an owner never clears it.
    pub spent: u128,
    /// The fees its payments could have cost so far, kept as `spent` is.
    pub fees: u128,
    /// The uptime of the keyring, in ms, from which it pays nothing more and its
    /// place in the table may be taken.
    pub expires: u64,
    pub recipients: Vec<[u8; 20]>,
}

#[derive(Default)]
pub struct Table {
    entries: Vec<Allowance>,
}

impl Table {
    /// Sets the allowance of an agent at uptime `now`. An agent allowed again
    /// keeps what it spent. A full table first lets go of allowances that
    /// have expired; an agent allowed after its old one was let go or
    /// revoked starts afresh.
    pub fn allow(&mut self, mut a: Allowance, now: u64) -> Result<(), Refusal> {
        if a.recipients.is_empty() || a.recipients.len() > RECIPIENTS {
            return Err(Refusal::Recipients);
        }
        if self.entries.len() == AGENTS {
            self.entries.retain(|e| e.expires > now || e.agent == a.agent);
        }
        let full = self.entries.len() == AGENTS;
        match self.entries.iter_mut().find(|e| e.agent == a.agent) {
            Some(e) => {
                a.spent = e.spent;
                a.fees = e.fees;
                *e = a;
            }
            None if full => return Err(Refusal::Full),
            None => {
                a.spent = 0;
                a.fees = 0;
                self.entries.push(a);
            }
        }
        Ok(())
    }

    /// The allowance of the agent at uptime `now`, if it has not expired and it
    /// covers what `ask` would sign: its chain,
    /// its fee within the ceiling, a named recipient and room in the limit.
    /// Nothing is counted: a payment is charged only once it is signed.
    pub fn check(&self, agent: &[u8; 32], ask: &Ask, now: u64) -> Result<&Allowance, Refusal> {
        let a = self.get(agent).ok_or(Refusal::NoAllowance)?;
        if now >= a.expires {
            return Err(Refusal::Expired);
        }
        if ask.chain != a.chain {
            return Err(Refusal::Chain);
        }
        if ask.amount == 0 {
            return Err(Refusal::Nothing);
        }
        let fees = ask.fee.and_then(|f| a.fees.checked_add(f));
        if fees.is_none_or(|f| f > a.max_fee) {
            return Err(Refusal::Fee);
        }
        admits(a.recipients.contains(&ask.recipient), a.spent, ask.amount, a.limit)
            .map(|()| a)
            .map_err(Refusal::from)
    }

    /// Counts a signed payment against the agent limit and its fees
    /// against the fee ceiling. `check` has said both fit.
    pub fn charge(&mut self, agent: &[u8; 32], ask: &Ask) {
        if let Some(a) = self.entries.iter_mut().find(|e| e.agent == *agent) {
            a.spent = a.spent.saturating_add(ask.amount);
            a.fees = a.fees.saturating_add(ask.fee.unwrap_or(u128::MAX));
        }
    }

    /// Takes away `agent` allowance, if `owner_pid` is the owner that set it.
    pub fn revoke(&mut self, agent: &[u8; 32], owner_pid: u32) -> Result<(), Refusal> {
        let at = (self.entries.iter())
            .position(|e| e.agent == *agent && e.owner_pid == owner_pid)
            .ok_or(Refusal::NoAllowance)?;
        self.entries.remove(at);
        Ok(())
    }

    pub fn get(&self, agent: &[u8; 32]) -> Option<&Allowance> {
        self.entries.iter().find(|e| e.agent == *agent)
    }
}
