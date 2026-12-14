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

//! A private payment, an insert or a withdrawal of the open account:
//! planned on the view, proved, and kept as the one call that settles it.

use shield_pool_wallet::{prove, Built, Gas, Session};
use shield_wire::Values;

use super::pool_args::{account, caps, units};
use super::pool_calls::keep;
use super::pool_node::Node;
use super::pool_session::with;
use super::{refuse, Answer};

/// Whether a withdrawal may go as an operation of the EntryPoint, the
/// gasless path. Off: the pool this shield reads does not bind the gas
/// fields of the operation to its proof, so the proof does not hold what
/// the operation pays for gas. The next pool version binds them,
/// and this is the one change that turns the path back on.
const OPERATIONS: bool = false;

pub(super) const NO_OPERATIONS: &str = "Withdrawing without gas is off until the pool binds \
                                        the gas of the operation to its proof. Withdraw from \
                                        an account that holds ETH for the gas.";
pub(super) const NOTHING_HELD: &str = "The pool account holds nothing to spend. Read the pool \
                                       first.";

/// What the fields ask for: the transfer to prove, and the fee caps when
/// it goes as an operation.
fn planned(session: &Session, f: &[&str]) -> Result<(Built, Option<Gas>), String> {
    let stop = |s: shield_pool_wallet::Stop| s.to_string();
    match f {
        ["send", asset, amount, to, sender] => {
            let (asset, sender) = (account(asset, "The asset")?, account(sender, "The sender")?);
            session.send(to, &asset, units(amount)?, sender).map(|b| (b, None)).map_err(stop)
        }
        ["insert", asset, sender] => {
            let (asset, sender) = (account(asset, "The asset")?, account(sender, "The sender")?);
            session.insert(&asset, sender).map(|b| (b, None)).map_err(stop)
        }
        ["withdraw", asset, amount, to, sender] => {
            let (asset, sender) = (account(asset, "The asset")?, account(sender, "The sender")?);
            let to = account(to, "The receiver")?;
            session.withdraw(to, &asset, units(amount)?, sender).map(|b| (b, None)).map_err(stop)
        }
        ["operation", asset, amount, to, _, max_fee, max_priority_fee] => {
            let (asset, to) = (account(asset, "The asset")?, account(to, "The receiver")?);
            let gas = caps(max_fee, max_priority_fee)?;
            let built = session.withdraw_by_operation(to, &asset, units(amount)?, gas);
            built.map(|b| (b, Some(gas))).map_err(stop)
        }
        _ => refuse("Name send, insert, withdraw or operation, and its fields."),
    }
}

/// A job. The hosts are held to the pin and the view to the pool before
/// the transfer is planned. The keys are held only while the transfer is
/// planned and while its call is written: a lock during the proof ends the
/// job with no call.
pub fn pool_spend(f: &[&str]) -> Answer {
    if f.first() == Some(&"operation") && !OPERATIONS {
        return refuse(NO_OPERATIONS);
    }
    let (built, gas) = with(|session| {
        if session.held().is_empty() {
            return refuse(NOTHING_HELD);
        }
        let pool = session.pool();
        let mut node = Node::of(pool.chain_id)?;
        super::pool_pin::guard(&mut node, &pool)?;
        super::pool_anchor::held(&mut node, session)?;
        planned(session, f)
    })?;
    let (relay, sender) = (gas.and_then(|g| g.relay()).unwrap_or(0), f.get(4).copied());
    crate::steps::serial("pool: prove");
    let proved = prove(built, &|stage| crate::steps::serial(&format!("pool: {stage:?}")))
        .map_err(|_| String::from("The proof could not be made."))?;
    let call = with(|session| match gas {
        Some(gas) => {
            let sender = account(sender.unwrap_or(""), "The sender")?;
            session.operation(&proved, gas, sender).map_err(|stop| stop.to_string())
        }
        None => Ok(session.settle(&proved)),
    })?;
    let mut v = Values::new();
    v.put("kind", f.first().copied().unwrap_or(""))
        .put("proof_bytes", &proved.proof.len().to_string())
        .put("relay", &relay.to_string());
    keep(&mut v, vec![call])?;
    Ok(v)
}

#[cfg(test)]
#[path = "pool_spend_test.rs"]
mod tests;
