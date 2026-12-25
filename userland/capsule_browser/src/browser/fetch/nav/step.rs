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

use crate::browser::fetch::net_wire::NetWire;
use crate::browser::fetch::progress::{status_at, waiting};
use crate::browser::fetch::run::run;
use crate::browser::net::mixnet::standing::{note, standing, waited, Standing};
use crate::browser::net::mixnet::{heard, Way};
use crate::browser::net::Source;
use crate::browser::omnibox::Change;
use crate::browser::state::State;

/// Step the navigation as far as it will go before `until`, keep the status
/// line on its phase, and land it in the call it ends. True when it landed.
pub(in crate::browser::fetch) fn step(state: &mut State, w: &mut NetWire, until: i64) -> bool {
    let Some(f) = state.fetch.as_mut() else { return false };
    run(w, f, until);
    if !f.ended() {
        let now = w.now_ms();
        let said = match f.way {
            Way::Proxy { net, port, .. } if waiting(f, now) => Some((net, heard(port))),
            _ => None,
        };
        /* What the proxy said of its network is what the bar says too. */
        let changed = said
            .and_then(|(net, h)| Some((net, standing(h)?)))
            .is_some_and(|(net, s)| note(net, s));
        /* While it connects, the bar counts the seconds. */
        let turned = said.is_some_and(|(net, _)| waited(net, now));
        state.status = status_at(f, now, said.map(|(_, h)| h));
        if changed || turned {
            state.mark(Change::Toolbar);
        }
        return false;
    }
    let Some(job) = state.fetch.take() else { return false };
    if let (Way::Proxy { net, .. }, None) = (job.way, job.error) {
        note(net, Standing::Up);
    }
    super::commit_nav::land_nav(state, w, job)
}
