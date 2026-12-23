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

//! What a payout still owes, asked of the pool itself: an account that
//! refuses a payout leaves no log of it, so the pool is asked for the
//! account on show, for another account of the wallet where the logs show a
//! payout to it, and for every receiver these words withdrew to. Each is
//! asked of two hosts (pool_hosts). A claim is made only of what the pool
//! answered it keeps, and pays that receiver alone, whoever sends it.

use shield_pool_wallet::{claim, owed, Chain, Pool, Session, Stop};
use shield_wire::{hex, Values};

use super::pool_args::account;
use super::pool_calls::keep;
use super::pool_node::Node;
use super::pool_session::with;
use super::{refuse, Answer};

/// The most lines of one answer: it stays under the 16 KiB of a message.
pub(super) const LINES: usize = 64;
pub(super) const NOTHING_OWED: &str =
    "The pool keeps nothing for that account. It may have been claimed already.";

/// The answer of the hosts as they gave it, without a second reason on top.
fn why(stop: Stop) -> String {
    match stop {
        Stop::Chain(why) => why,
        other => other.to_string(),
    }
}

/// The payouts `pool` keeps for the receivers of `session`. One that could
/// not be read ends it: a list with a gap would read as nothing owed.
pub(super) fn listed(
    chain: &mut dyn Chain,
    session: &Session,
    own: &[[u8; 20]],
    assets: &[[u8; 20]],
) -> Answer {
    let (pool, payees) = (session.pool(), session.payees(own, assets));
    let (mut v, mut found) = (Values::new(), 0usize);
    for payee in &payees {
        let amount = owed(chain, &pool.address, payee).map_err(why)?;
        if amount == 0 {
            continue;
        }
        found += 1;
        if found <= LINES {
            v.put("owed", &format!("{}|{}|{amount}", hex(&payee.0), hex(&payee.1)));
        }
    }
    v.put("asked", &payees.len().to_string()).put("more", &found.saturating_sub(LINES).to_string());
    Ok(v)
}

/// A job: the assets, comma separated, then the accounts of the wallet, the
/// one on show first.
pub fn pool_owed(f: &[&str]) -> Answer {
    let [assets, own @ ..] = f else { return refuse("Name the assets and the accounts.") };
    let assets: Result<Vec<_>, _> = assets.split(',').map(|a| account(a, "An asset")).collect();
    let own: Result<Vec<_>, _> = own.iter().map(|a| account(a, "An account")).collect();
    let (assets, own) = (assets?, own?);
    with(|session| {
        let pool = session.pool();
        let mut node = Node::of(pool.chain_id)?;
        super::pool_pin::guard(&mut node, &pool)?;
        listed(&mut node, session, &own, &assets)
    })
}

/// The call that pays `to` what the pool keeps for it in `asset`, and how
/// much that is now.
pub(super) fn made(chain: &mut dyn Chain, pool: &Pool, to: [u8; 20], asset: [u8; 20]) -> Answer {
    let payee = (to, asset);
    let amount = owed(chain, &pool.address, &payee).map_err(why)?;
    if amount == 0 {
        return refuse(NOTHING_OWED);
    }
    let mut v = Values::new();
    v.put("amount", &amount.to_string());
    keep(&mut v, vec![claim(pool, &payee).map_err(why)?])?;
    Ok(v)
}

/// A job: the receiver and the asset.
pub fn pool_claim(f: &[&str]) -> Answer {
    let [to, asset] = f else { return refuse("Name the receiver and the asset.") };
    let (to, asset) = (account(to, "The receiver")?, account(asset, "The asset")?);
    with(|session| {
        let pool = session.pool();
        let mut node = Node::of(pool.chain_id)?;
        super::pool_pin::guard(&mut node, &pool)?;
        made(&mut node, &pool, to, asset)
    })
}

#[cfg(test)]
#[path = "pool_owed_test.rs"]
mod tests;
