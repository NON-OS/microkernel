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

//! Read the pool to the head of the chain.

use super::pool_node::Node;
use super::pool_session::{remember, with};
use super::Answer;

/// A job: the logs of the pool, a page at a time, into the open account.
pub fn pool_sync() -> Answer {
    with(|session| {
        let mut node = Node::of(session.pool().chain_id)?;
        let read = session
            .sync(&mut node, &|block, head| crate::steps::serial(&format!("pool: {block}/{head}")))
            .map_err(super::sync::scan_failed)?;
        let pool = session.pool();
        for held in session.held() {
            // A unit that cannot be asked now leaves its amount in units.
            let _ = super::pool_units::of(&mut node, &pool.address, &held.asset);
        }
        super::pool_units::read_stake(&mut node, &pool.address);
        let mut v = remember(session, true)?;
        v.put("head", &read.head.to_string()).put("events", &read.events.to_string());
        Ok(v)
    })
}
