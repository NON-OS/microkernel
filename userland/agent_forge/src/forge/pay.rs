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

use agent_graph::encode::graph_hash;
use agent_graph::event::Event;
use agent_graph::{Graph, Unit};
use nonos_allowance::{Allowance, Ask, Refusal};

use super::config::Config;
use super::error::ForgeError;
use super::steps::Work;
use crate::engine::Engine;
use crate::purse::{agent_id, asked, Keyring};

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

/// The agent of each task, allowed by the owner to pay whom `cfg.pay` names up
/// to what is left of the NOX limit of its task once `spent`, the payments its
/// log granted, are taken off. A keyring keeps what an agent spent only for
/// as long as it lives, and the host lives as long as the forge: a run
/// taken up again would otherwise give its agents the whole limit twice. A
/// keyring that does remember counts the payments twice and refuses early,
/// never late. With no one to pay, no agent is allowed at all.
pub fn allow(
    keyring: &mut dyn Keyring,
    graph: &Graph,
    cfg: &Config,
    spent: &[u64],
) -> Result<Vec<[u8; 32]>, ForgeError> {
    let hash = graph_hash(graph);
    let mut agents = Vec::new();
    for (i, t) in graph.tasks.iter().enumerate() {
        let agent = agent_id(&hash, i as u16);
        if !cfg.pay.is_empty() {
            let paid = spent.get(i).copied().unwrap_or(0);
            let limit = u128::from(t.limit.get(Unit::Nox).saturating_sub(paid));
            let a = Allowance {
                agent,
                key: 0,
                owner_pid: 0,
                chain: cfg.chain,
                max_fee: cfg.max_fee,
                limit,
                spent: 0,
                fees: 0,
                expires: 0,
                recipients: cfg.pay.clone(),
            };
            // It lasts as long as its task may: the wall time of the task.
            keyring.allow(a, t.limit.get(Unit::Wall).saturating_mul(1000)).map_err(|why| {
                ForgeError::Plan(format!("the keyring refused an allowance: {why:?}"))
            })?;
        }
        agents.push(agent);
    }
    Ok(agents)
}

/// The allowance of every task taken away once the run is over: none of its
/// agents pays again, and the table of the keyring has room for those of the next run.
/// One already gone, expired and let go, is gone as it should be.
pub fn revoke_all(
    keyring: &mut dyn Keyring,
    cfg: &Config,
    agents: &[[u8; 32]],
) -> Result<(), ForgeError> {
    if cfg.pay.is_empty() {
        return Ok(());
    }
    for agent in agents {
        match keyring.revoke(agent) {
            Ok(()) | Err(Refusal::NoAllowance) => {}
            Err(why) => {
                return Err(ForgeError::Plan(format!("the keyring refused a revoke: {why:?}")))
            }
        }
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
