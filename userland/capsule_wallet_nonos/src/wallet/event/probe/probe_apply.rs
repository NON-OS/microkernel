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

//! Applying a finished snapshot of the account to the state.

use crate::wallet::net::read_snapshot::Snapshot;
use crate::wallet::state::State;

/// Apply a snapshot, returning whether anything shown changed.
pub(in crate::wallet::event) fn apply(state: &mut State, snap: Snapshot) -> bool {
    use super::reading::take;
    let staking = crate::wallet::chain::current().staking.is_some();
    let asked = if staking { 9 } else { 5 };
    let came = super::probe_came::came(&snap);
    if snap.nonce.is_some() && !state.reads.nonce_ready {
        state.send.nonce = snap.nonce.unwrap_or(0);
    }
    let mut changed =
        take(snap.eth_balance, &mut state.reads.balance_wei, &mut state.reads.balance_ready);
    changed |= take(snap.nonce, &mut state.reads.live_nonce, &mut state.reads.nonce_ready);
    changed |= take(snap.fee, &mut state.reads.fee_wei, &mut state.reads.fee_ready);
    let nox = &mut state.nox;
    changed |= take(snap.nox_balance, &mut nox.balance_wei, &mut nox.balance_ready);
    changed |= take(snap.usdc_balance, &mut state.reads.usdc_units, &mut state.reads.usdc_ready);
    let nox = &mut state.nox;
    changed |= take(snap.claimable, &mut nox.claimable_wei, &mut nox.claimable_ready);
    changed |= take(snap.positions, &mut nox.positions, &mut nox.positions_ready);
    changed |= take(snap.passes, &mut nox.passes, &mut nox.passes_ready);
    let total = snap.stats.as_ref().map(|s| s.total);
    let rewards = snap.stats.as_ref().map(|s| s.rewards);
    let apr = snap.stats.as_ref().and_then(|s| s.apr);
    changed |= take(total, &mut nox.total_staked_wei, &mut nox.stats_ready);
    if let Some(r) = rewards {
        nox.rewards_distributed_wei = r;
    }
    /* A rate that cannot be worked out (nothing staked) is not the last one. */
    changed |= take(apr, &mut nox.apr_bps, &mut nox.apr_ready);
    let status: &'static [u8] = match came {
        0 => {
            /* An answer with no readings in it: the link is checked again. */
            state.net.link.rpc_chain_ok = false;
            b"the network answered without any readings, checking the link again"
        }
        n if n < asked => b"some readings did not come, shown as not read",
        _ => state.net.link.status,
    };
    /* A token whose code is not the pinned code shows no balance at all. */
    let status = if snap.nox_unrecognised {
        changed |= nox_cleared(state);
        UNRECOGNISED
    } else {
        status
    };
    changed |= status != state.status;
    state.status = status;
    changed
}

const UNRECOGNISED: &[u8] = b"token contract not recognised, nothing read";

fn nox_cleared(state: &mut State) -> bool {
    let was = state.nox.balance_ready;
    state.nox.balance_ready = false;
    state.nox.balance_wei = [0; 32];
    was
}
