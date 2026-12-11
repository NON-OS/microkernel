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

//! The payments the answer of an agent asks for, put to the keyring only once
//! the change it gave with them has passed its sealed tests and review and
//! is about to merge, each recorded as a `spend` event, granted or refused. The keyring decides; the
//! replay holds a granted spend to the NOX limit of the task as well.

use agent_graph::event::Event;
use nonos_allowance::Ask;

use super::config::Config;
use super::error::ForgeError;
use super::steps::Work;
use crate::engine::Engine;
use crate::purse::asked;

pub fn pay<E: Engine>(w: &mut Work<E>, i: u16, n: u16, answer: &str) -> Result<(), ForgeError> {
    let agent = w.agents[usize::from(i)];
    for a in asked(answer) {
        // The forge writes no transaction and pays no fee: it asks on the
        // owner chain, and the keyring that signs a transaction counts that
        // the fee of the transaction against the ceiling.
        let (chain, fee) = (w.cfg.chain, Some(0));
        let ask = Ask { recipient: a.recipient, amount: a.amount, chain, fee };
        let granted = w.keyring.spend(&agent, &ask).is_ok();
        // The address as a 32-byte word, as the chain writes it.
        let mut recipient = [0u8; 32];
        recipient[12..].copy_from_slice(&a.recipient);
        let amount = u64::try_from(a.amount).unwrap_or(u64::MAX);
        w.rec.emit(i, n, Event::Spend { amount, recipient, granted })?;
    }
    Ok(())
}

/// What a coder is told of paying: nothing when its owner lets it pay no
/// one, and otherwise how to ask, whom, and how much it has in all.
pub fn paying(cfg: &Config, limit: u64) -> Option<String> {
    if cfg.pay.is_empty() {
        return None;
    }
    let whom: Vec<String> =
        cfg.pay.iter().map(|r| r.iter().map(|b| format!("{b:02x}")).collect()).collect();
    Some(format!(
        "If the task needs something that costs NOX, ask for it on a line of its own: \
         SPEND <amount> <recipient>. You may pay {} in all, only to: {}. The keyring refuses anything else.",
        limit,
        whom.join(", ")
    ))
}
