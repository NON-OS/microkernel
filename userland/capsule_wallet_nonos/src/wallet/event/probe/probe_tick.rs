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

use nonos_app_skeleton::EventOutcome;

use crate::wallet::net::step::Job;
use crate::wallet::state::State;

use super::probe_finish::finish;
pub(crate) use super::probe_kick::probe_kick;

/// Refresh the account, a step per tick. The expensive network
/// self-diagnostic (the Nym service, the full TLS check) runs once to confirm
/// the link; after that every refresh is a single batched round trip that
/// fetches balance, nonce, fee and the staking figures over one connection.
/// The payments still on their way, on this network and account, are read
/// first, all in one batch with the newest block and the account's nonces. No step waits on
/// the network longer than a slice (`net::step`), and only a finished job
/// touches the state. Returns Repaint only when a shown value actually
/// changed, so a steady screen does not recomposite every cycle. On a
/// failed fetch the link is marked degraded so the next refresh re-runs the
/// diagnostic and reconnects. `due` begins a refresh when none is under way.
pub fn probe_tick(state: &mut State, due: bool) -> EventOutcome {
    if state.net.job.is_none() {
        /* With the link down the scan waits for the refresh that is due. */
        let scanning = crate::wallet::accounts::scanning(state) && state.net.link.rpc_chain_ok;
        /* A refresh that is due goes before the next batch of the history. */
        let reading = !due && !scanning && state.net.link.rpc_chain_ok;
        if reading {
            state.net.job = crate::wallet::history::reading::job(state);
            if state.net.job.is_some() {
                return EventOutcome::Idle;
            }
        }
        if !due && !scanning {
            return EventOutcome::Idle;
        }
        state.net.probe_step = 0;
        /* The look for further accounts goes first while it runs. */
        let scan = match scanning {
            true => crate::wallet::accounts::scan_job(state),
            false => None,
        };
        let chain = crate::wallet::chain::current().id;
        let sent = &state.broadcast.sent;
        let settle = crate::wallet::accounts::settle(state).map(|p| p.address);
        let waiting = |a: &[u8; 20]| !sent.open(chain, a).is_empty();
        let (me, by_settle) = (&state.acct.address, settle.as_ref().map(|p| (p, waiting(p))));
        let from = crate::wallet::send::sender::follow_next(me, waiting(me), by_settle);
        /* A once-only address is asked about by itself, every other refresh. */
        let once = match state.net.once.take() {
            Some(last) => {
                state.net.once_at = last;
                None
            }
            None => sent.open_once(chain, me, state.net.once_at),
        };
        state.net.job = Some(if let Some(job) = scan {
            job
        } else if let Some((at, hashes)) = once {
            let host = crate::wallet::net::step::follow_host(sent.doubted_of(&hashes));
            state.net.once = Some(at);
            Job::follow(hashes, &at, host)
        } else if let Some(from) = from {
            let host = crate::wallet::net::step::follow_host(sent.doubted(chain, from));
            Job::follow(sent.open(chain, from), from, host)
        } else {
            account_job(state)
        });
    }
    let Some(finished) = state.net.job.as_mut().and_then(Job::step) else {
        return EventOutcome::Idle;
    };
    state.net.job = None;
    outcome(finish(state, finished))
}

/// The diagnostic while the link is unconfirmed, the snapshot after.
pub(in crate::wallet::event) fn account_job(state: &State) -> Job {
    /* A host is read from only once it answered this network's chain id. */
    if state.net.link.rpc_chain_ok && state.net.link.rpc_host == crate::wallet::chain::rpc_host() {
        Job::snapshot(&state.acct.address)
    } else {
        Job::probe()
    }
}

fn outcome(changed: bool) -> EventOutcome {
    if changed {
        EventOutcome::Repaint
    } else {
        EventOutcome::Idle
    }
}
