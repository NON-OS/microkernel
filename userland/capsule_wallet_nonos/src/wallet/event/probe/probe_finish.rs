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

//! Taking the result of a finished refresh job into the state.

use crate::wallet::net::step::Finished;
use crate::wallet::state::State;

use super::probe_apply::apply;
use super::probe_follow::followed_now;
use super::probe_tick::account_job;

/// Take the result of a finished job, returning whether anything shown changed.
pub(in crate::wallet::event) fn finish(state: &mut State, finished: Finished) -> bool {
    match finished {
        Finished::Probe(net) => {
            let changed = net.status != state.status;
            state.net.link = net;
            state.status = state.net.link.status;
            changed
        }
        Finished::Snapshot { snap, address, chain, host } => {
            /* A read of a network left since says nothing of this one. */
            let here = chain == crate::wallet::chain::current().id;
            let read = snap.as_deref().filter(|_| here);
            if crate::wallet::accounts::scan_took(state, &address, read) {
                return true;
            }
            /* Asked for an account or a network no longer open. */
            if address != state.acct.address || chain != crate::wallet::chain::current().id {
                return false;
            }
            match snap {
                Some(snap) => {
                    /* A new block read is news on Home, whatever else moved. */
                    let mut newer = false;
                    if let Some(block) = snap.head {
                        let route = state.net.link.route.map_or("", |r| r.label());
                        let at_ms = nonos_libc::mk_uptime_ms();
                        /* As the screens may say it: Local dev chain by name. */
                        let host = crate::wallet::chain::host_shown(host);
                        let read =
                            crate::wallet::net::last_read::LastRead { block, host, route, at_ms };
                        let slot =
                            &mut state.net.last_read[usize::from(crate::wallet::chain::picked())];
                        newer = slot.is_none_or(|r| r.block != block || r.host != host);
                        *slot = Some(read);
                    }
                    apply(state, *snap) | newer
                }
                None => {
                    // The link dropped; fall back to the diagnostic next refresh.
                    state.net.link.rpc_chain_ok = false;
                    state.status = b"reconnecting to the network";
                    true
                }
            }
        }
        Finished::Logs { rows, who, stretch, page } => {
            crate::wallet::history::reading::took(state, &who, &stretch, page, rows.as_deref());
            true
        }
        Finished::Follow { followed, address, chain } => {
            let settle = crate::wallet::accounts::settle(state).map(|p| p.address);
            let ours =
                crate::wallet::send::sender::ours(&address, &state.acct.address, settle.as_ref())
                    || state.net.once == Some(address);
            let here = ours && chain == crate::wallet::chain::current().id;
            let changed = match followed {
                Some(f) if here => {
                    let changed = followed_now(state, f);
                    crate::wallet::history::keep(state);
                    changed
                }
                _ => false,
            };
            /* The account is read in the same refresh, as it always was. */
            state.net.job = Some(account_job(state));
            changed
        }
    }
}
