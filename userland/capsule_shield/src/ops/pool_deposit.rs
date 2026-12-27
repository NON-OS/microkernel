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

//! The calls of a public payment into a note of the open account.

use shield_pool_wallet::Session;
use shield_wire::{hex, Values};

use super::pool_args::{account, units};
use super::pool_calls::keep;
use super::pool_node::Node;
use super::pool_session::with;
use super::{refuse, Answer};

/// The answer for `amount` units of `asset` at `unit` base units each.
pub(super) fn made(session: &Session, asset: &[u8; 20], amount: u64, unit: u128) -> Answer {
    let d = session.deposit(asset, amount, unit).map_err(|stop| stop.to_string())?;
    let mut v = Values::new();
    v.put("unit", &unit.to_string()).put("cost", &d.cost.to_string()).put("cm", &hex(&d.cm));
    keep(&mut v, d.approve.into_iter().chain([d.pay]).collect())?;
    Ok(v)
}

/// A job: hold the hosts to the pin and the read to the pool, ask the pool
/// for the unit of the asset, then make the calls.
pub fn pool_deposit(f: &[&str]) -> Answer {
    let [asset, amount] = f else { return refuse("Name the asset and the units.") };
    let (asset, amount) = (account(asset, "The asset")?, units(amount)?);
    with(|session| {
        let pool = session.pool();
        let mut node = Node::of(pool.chain_id)?;
        super::pool_pin::guard(&mut node, &pool)?;
        super::pool_anchor::held_or_forget(&mut node, session)?;
        let unit = super::pool_units::of(&mut node, &pool.address, &asset)?;
        made(session, &asset, amount, unit)
    })
}
