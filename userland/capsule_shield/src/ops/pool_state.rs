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

//! What the open account of the pool holds.

use shield_pool_wallet::Session;
use shield_wire::{hex, Values};

use super::Answer;

/// The values of `session`: `read` says whether a sync has read the pool.
pub(super) fn values(session: &Session, read: bool) -> Result<Values, String> {
    let (pool, (_, view)) = (session.pool(), session.parts());
    let mut v = Values::new();
    v.put("open", "1")
        .put("chain", &pool.chain_id.to_string())
        .put("pool", &hex(&pool.address))
        .put("address", &session.address().map_err(|stop| stop.to_string())?);
    if read {
        v.put("read_to", &session.read_to().to_string())
            .put("transfers", &view.tree().count().to_string())
            .put("waiting", &view.waiting().len().to_string());
        if let Some(wei) = super::pool_units::staked() {
            v.put("stake", &wei.to_string());
        }
        for h in session.held() {
            let unit =
                super::pool_units::known(&h.asset).map(|u| u.to_string()).unwrap_or_default();
            let one = session.one_payment(&h.asset);
            let line =
                format!("{}|{}|{}|{}|{unit}|{one}", hex(&h.asset), h.spendable, h.pending, h.notes);
            v.put("held", &line);
        }
    }
    Ok(v)
}

/// Answered at once from what the last open or sync kept.
pub fn pool_state() -> Answer {
    let mut v = Values::new();
    match super::pool_session::seen()? {
        Some(kept) => kept.lines().filter_map(|l| l.split_once('=')).for_each(|(k, val)| {
            v.put(k, val);
        }),
        None => {
            v.put("open", "0");
        }
    }
    Ok(v)
}
