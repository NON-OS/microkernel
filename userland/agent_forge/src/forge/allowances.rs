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

//! The agent of each task allowed to pay while its task runs, from its start to
//! its merge or end, and no longer: the time of an allowance starts with its
//! task, and the table of the keyring holds only the tasks under way.

use agent_graph::encode::graph_hash;
use agent_graph::{Graph, Unit};
use nonos_allowance::{Allowance, Refusal};

use super::config::Config;
use super::error::ForgeError;
use super::steps::Work;
use crate::engine::Engine;
use crate::purse::{agent_id, Keyring};

/// The agent of each task, by the graph and the place of the task in it.
pub fn agents(graph: &Graph) -> Vec<[u8; 32]> {
    let hash = graph_hash(graph);
    (0..graph.tasks.len()).map(|i| agent_id(&hash, i as u16)).collect()
}

/// Task `i` agent allowed, as its task starts, by the owner to pay whom
/// `cfg.pay` names up to what is left of the NOX limit of the task once `spent`,
/// the payments its log granted, is taken off, for as long as the task may
/// run from now. A keyring keeps what an agent spent only for as long as it
/// lives, and the host lives as long as the forge: a run taken up again
/// would otherwise give its agents the whole limit twice. A keyring that
/// does remember counts the payments twice and refuses early, never late.
/// With no one to pay, no agent is allowed at all.
pub fn allow_task<E: Engine>(w: &mut Work<E>, i: u16) -> Result<(), ForgeError> {
    if w.cfg.pay.is_empty() {
        return Ok(());
    }
    let t = &w.graph.tasks[usize::from(i)];
    let paid = w.rec.project().runs[usize::from(i)].used.get(Unit::Nox);
    let a = Allowance {
        agent: w.agents[usize::from(i)],
        key: 0,
        owner_pid: 0,
        chain: w.cfg.chain,
        max_fee: w.cfg.max_fee,
        limit: u128::from(t.limit.get(Unit::Nox).saturating_sub(paid)),
        spent: 0,
        fees: 0,
        expires: 0,
        recipients: w.cfg.pay.clone(),
    };
    // It lasts as long as its task may from its start: the wall time of the task.
    let for_ms = t.limit.get(Unit::Wall).saturating_mul(1000);
    w.keyring
        .allow(a, for_ms)
        .map_err(|why| ForgeError::Plan(format!("the keyring refused an allowance: {why:?}")))
}

/// Task the allowance of `i` taken away once the task has merged or ended, so its
/// place in the table of the keyring is free for the next task.
pub fn revoke_task<E: Engine>(w: &mut Work<E>, i: u16) -> Result<(), ForgeError> {
    let agent = w.agents[usize::from(i)];
    revoke_all(w.keyring, w.cfg, &[agent])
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
