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

//! The payouts the pool keeps for accounts that refused them: read after
//! every reading of the pool, and claimed by one call that this account
//! sends and that pays the account it names alone. The wallet checks that
//! call against the payout it was asked for before it is shown or signed.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use shield_wire::{field, hex, OP_POOL_CLAIM, OP_POOL_OWED};

use super::pool_call::contract;
use super::pool_check::claim_ok_head;
use super::pool_facts::asset_of;
use super::pool_flow::{fail, next};
use super::pool_owed::{owed_from, Kept, Payout};
use super::pool_plan::{calls_from, NO_PLAN};
use crate::wallet::act::Purpose;
use crate::wallet::send::exact::exact_text;
use crate::wallet::send::{asset_name, decimals, ASSET_ETH, ASSET_NOX, ASSET_USDC, NO_ESTIMATE};
use crate::wallet::state::shield_ui::{Kind, PoolFlow, SHIELD_HOME, SHIELD_REVIEW};
use crate::wallet::state::State;

const COINS: [u8; 3] = [ASSET_ETH, ASSET_NOX, ASSET_USDC];

pub const TAKEN: &str = "Withdrawal confirmed. The amount is in the account it named.";
pub const READING: &str =
    "The withdrawal is in a block. Whether its account took the amount is being read.";
const UNREAD: &str = "The withdrawal is in a block. Whether its account took the amount could \
    not be read. Read the pool again.";
/// The network would not estimate the claim.
pub const REFUSED_AGAIN: &str = "This claim would likely fail: the account still refuses the \
    payout, or somebody claimed it already. Nothing was signed, and the pool keeps what was \
    not claimed.";
/// The claim reverted in its block.
pub const REVERTED: &str = "The claim reverted: the account refused the payout again, or \
    somebody claimed it first. Only the fee was spent, and the pool keeps what was not claimed.";
pub const PAID: &str = "The claim is in a block: the pool paid the account it named.";

/// The coin of a payout as the wallet numbers it, None for one it does not
/// show.
pub fn coin(k: &Kept) -> Option<u8> {
    asset_of(&k.asset, &COINS.map(|a| (a, contract(a))))
}

/// A payout as an exact amount and its coin.
pub fn sum(coin: u8, amount: u128) -> String {
    format!("{} {}", exact_text(amount, decimals(coin)), asset_name(coin))
}

/// Why a call could not be reviewed: a claim the network would not estimate
/// has reasons of its own.
pub fn in_words(state: &State, purpose: Purpose, why: &'static str) -> &'static str {
    let claim = purpose == Purpose::Shield && state.shield_ui.flow.kind == Kind::Claim;
    if claim && why == NO_ESTIMATE {
        REFUSED_AGAIN
    } else {
        why
    }
}

/// Start the job that asks the pool what it keeps for the accounts of this
/// wallet and for every account it withdrew to.
pub fn read(state: &mut State) {
    let assets = COINS.map(|a| hex(&contract(a))).join(",");
    let mut own = Vec::from([state.acct.address]);
    own.extend(state.acct.list.iter().map(|a| a.address).filter(|a| *a != state.acct.address));
    let own: Vec<String> = own.iter().map(|a| hex(a)).collect();
    let mut fields = Vec::from([assets.as_str()]);
    fields.extend(own.iter().map(String::as_str));
    super::job::start(state, OP_POOL_OWED, &fields);
}

/// The answer of that job; what became of the last withdrawal is said.
pub fn read_done(state: &mut State, body: &str) {
    match owed_from(body) {
        Ok(owed) => {
            (state.shield_ui.owed.read, state.shield_ui.owed.failed) = (Some(owed), None);
            settled(state);
        }
        Err(why) => not_read(state, why),
    }
}

/// It could not be read: what was known before is no longer shown.
pub fn not_read(state: &mut State, why: &str) {
    state.shield_ui.owed.read = None;
    state.shield_ui.owed.failed = Some(String::from(why));
    settled(state);
}

fn settled(state: &mut State) {
    let Some((to, asset)) = state.shield_ui.owed.settled.take() else { return };
    let coin = asset_of(&asset, &COINS.map(|a| (a, contract(a))));
    let news = match (state.shield_ui.owed.payout(&to, &asset), coin) {
        (Payout::Taken, _) => String::from(TAKEN),
        (Payout::Kept(amount), Some(coin)) => format!(
            "The withdrawal is in a block, but its account did not take all it was paid: the \
             pool keeps {} for it, listed below.",
            sum(coin, amount)
        ),
        _ => String::from(UNREAD),
    };
    state.shield_ui.news = Some(news);
}

/// Ask for the claim of the `i`th payout listed.
pub fn claim(state: &mut State, i: u8) {
    let listed = state.shield_ui.owed.read.as_ref().and_then(|o| o.list.get(usize::from(i)));
    let Some(k) = listed.copied().filter(|k| coin(k).is_some()) else { return };
    if !crate::wallet::screen::shield::pool_review::idle(state) {
        return;
    }
    (state.shield_ui.failure, state.shield_ui.news) = (None, None);
    /* The settle account sends the claim, as every call but a deposit. */
    if let Err(why) = crate::wallet::accounts::ensure_settle(state) {
        return state.shield_ui.failure = Some(String::from(why));
    }
    state.shield_ui.flow =
        PoolFlow { kind: Kind::Claim, asset: k.asset, receiver: k.to, ..Default::default() };
    (state.shield_ui.screen, state.shield_ui.from) = (SHIELD_REVIEW, SHIELD_HOME);
    if !super::job::start(state, OP_POOL_CLAIM, &[&hex(&k.to), &hex(&k.asset)]) {
        stopped(state);
    }
}

/// No claim came of it: back to Notes, with the reason left standing.
pub fn stopped(state: &mut State) {
    state.shield_ui.flow = Default::default();
    state.shield_ui.screen = SHIELD_HOME;
}

/// The answer of the claim job: kept only if it is one call to the pool,
/// with no wei, of the length of a claim.
pub fn planned(state: &mut State, body: &str) {
    let pool = crate::wallet::chain::current().pool.as_ref().map(|p| p.address);
    let amount = field(body, "amount").and_then(|n| n.parse::<u128>().ok()).filter(|n| *n > 0);
    let asked = state.shield_ui.flow.kind == Kind::Claim;
    match (pool.filter(|_| asked), amount, calls_from(body)) {
        (Some(pool), Some(amount), Ok(calls)) if claim_ok_head(&calls, &pool) => {
            let flow = &mut state.shield_ui.flow;
            (flow.base, flow.calls, flow.at) = (amount, calls, 0);
            next(state);
        }
        _ => fail(state, NO_PLAN),
    }
}
