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

//! What the pool still owes. A payout its receiver refused is kept in the
//! pool in the name of that receiver, with no log of its own: only the pool,
//! asked for a receiver and an asset, tells it. Anyone may send the claim
//! that pays it, and it pays the receiver alone.

use std::collections::BTreeSet;

use nonos_eth_rpc::request_eth_call;
use shielded_pool_core::note::Asset;
use shielded_pool_core::record::Record;
use shielded_pool_core::scan::Event;
use stark8::keccak::keccak256;

use crate::{Call, Chain, Pool, Session, Stop};

/// An account and an asset it was paid in.
pub type Payee = ([u8; 20], Asset);

/// Every account the pool paid out to, whoever sent the payout.
#[derive(Debug, Default)]
pub(crate) struct Payouts(BTreeSet<Payee>);

impl Payouts {
    pub(crate) fn read(&mut self, event: &Event) {
        let Event::Settled(s) = event else { return };
        if let Some(r) = Record::decode(&s.record).ok().filter(|r| r.amount_out != 0) {
            self.0.insert((r.counterparty, r.asset));
        }
    }
}

impl Session {
    /// The receivers whose refused payouts this wallet has to know of, each
    /// once: the first of `own`, the account on show, in each of `assets`;
    /// another of `own` only where the logs show a payout to it, so a node
    /// is not told which accounts are of one wallet for nothing; and every
    /// receiver this wallet withdrew to, which its words alone bring back.
    pub fn payees(&self, own: &[[u8; 20]], assets: &[Asset]) -> Vec<Payee> {
        let mut out: Vec<Payee> = Vec::new();
        let paid = |p: &Payee| Some(&p.0) == own.first() || self.paid_out.0.contains(p);
        let mine = own.iter().flat_map(|who| assets.iter().map(|asset| (*who, *asset)));
        let sent = self.view.sent().iter().filter(|s| s.amounts[1] != 0);
        for p in mine.filter(paid).chain(sent.map(|s| (s.counterparty, s.asset))) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
        out
    }
}

/// The call of `signature` for `payee`.
fn data(signature: &[u8], (who, asset): &Payee) -> Result<Vec<u8>, Stop> {
    let mut data = keccak256(signature).get(..4).ok_or(Stop::Reply)?.to_vec();
    for word in [who, asset] {
        data.extend([0u8; 12]);
        data.extend(word);
    }
    Ok(data)
}

/// The base units `pool` keeps for `payee` now.
pub fn owed(chain: &mut dyn Chain, pool: &[u8; 20], payee: &Payee) -> Result<u128, Stop> {
    let body = request_eth_call(pool, &data(b"owed(address,address)", payee)?, 1);
    let reply = chain.ask(&body).map_err(Stop::Chain)?;
    crate::unit::one_word(&reply).as_ref().and_then(crate::unit::low).ok_or(Stop::Reply)
}

/// The call that pays `payee` all that `pool` keeps for it. It carries no
/// wei, and the pool refuses it when nothing is kept.
pub fn claim(pool: &Pool, payee: &Payee) -> Result<Call, Stop> {
    Ok(Call { to: pool.address, value: 0, data: data(b"claim(address,address)", payee)? })
}
