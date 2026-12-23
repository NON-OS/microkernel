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

//! The transactions a held review will send, by their own ids (REVIEW_SIGNED).

use nox_shield_core::ffi::{ReviewedAct, ReviewedTx};
use shield_wire::{hex, SignedTx, SignedWhat, Values};

use super::held::wallet;
use super::{refuse, Answer};

pub fn signed(f: &[&str]) -> Answer {
    let [id] = f else { return refuse("Name the review.") };
    let id: u64 = id.parse().map_err(|_| String::from("That review is not a number."))?;
    let (from, txs) = wallet()?.signed_review(id).map_err(|e| e.to_string())?;
    let mut v = Values::new();
    v.put("from", &hex(&from));
    for t in &txs {
        v.put("signed", &line(t).ok_or("The fee of that review is out of range.")?);
    }
    Ok(v)
}

fn line(t: &ReviewedTx) -> Option<String> {
    let signed = SignedTx {
        hash: t.hash,
        chain: t.tx.chain_id,
        nonce: t.tx.nonce,
        to: t.tx.to,
        fee_cap: u128::from(t.tx.gas).checked_mul(t.tx.max_fee)?,
        value: t.tx.value,
        what: match t.act {
            ReviewedAct::Approval => SignedWhat::Approval,
            ReviewedAct::Deposit => SignedWhat::Deposit,
            ReviewedAct::Settle => SignedWhat::Settle,
        },
        coin: String::from(t.coin.symbol()),
        amount: t.amount,
    };
    Some(signed.line())
}
