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
    let (built, gas, own) = with(|session| {
        if session.held().is_empty() {
            return refuse(NOTHING_HELD);
        }
        let pool = session.pool();
        let mut node = Node::of(pool.chain_id)?;
        super::pool_pin::guard(&mut node, &pool)?;
        super::pool_anchor::held_or_forget(&mut node, session)?;
        let own = session.inserts_own();
        planned(session, f).map(|(built, gas)| (built, gas, own))
    })?;
    let relay = gas.and_then(|g| g.relay()).unwrap_or(0);
    // The account that sends the call: the sender of a settle, the
    // beneficiary of an operation.
    let sender = match f {
        ["insert", _, sender] => *sender,
        _ => f.get(4).copied().unwrap_or(""),
    };
    crate::steps::serial("pool: prove");
    let proved = prove(built, &|stage| crate::steps::serial(&format!("pool: {stage:?}")))
        .map_err(|_| String::from("The proof could not be made."))?;
    let call = with(|session| {
        let sender = account(sender, "The sender")?;
        let call = match gas {
            Some(gas) => session.operation(&proved, gas, sender),
            None => session.settle(&proved, sender),
        };
        call.map_err(|stop| stop.to_string())
    })?;
    let mut v = Values::new();
    v.put("kind", f.first().copied().unwrap_or(""))
        .put("proof_bytes", &proved.proof.len().to_string())
        .put("relay", &relay.to_string());
    // What an insert does for this account: its payments it puts in the
    // tree, and those it leaves waiting for the next.
    if f.first() == Some(&"insert") {
        v.put("mine", &own.0.to_string()).put("left", &own.1.to_string());
    }
    keep(&mut v, vec![call])?;
    Ok(v)
}

#[cfg(test)]
#[path = "pool_spend_test.rs"]
mod tests;
