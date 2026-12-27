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
//! A private payment, a withdrawal or an insert on the depth 26 pool. The
//! shield proves it on this machine and answers one settle call; the
//! wallet checks that call against what was asked (pool_spend_check),
//! reviews it like any payment and signs it with the settle account
//! (send::sender), which sends it itself: no relayer and no bundler stands
//! between it and the pool.

use alloc::format;
use alloc::string::String;

use shield_wire::{hex, OP_POOL_SPEND};

use super::pool_call::contract;
use super::pool_flow::{fail, next};
use super::pool_plan::calls_from;
use super::pool_reply::pool_text_ok;
use super::pool_spend_check::settle_only;
use super::pool_units::units_of;
use super::pool_view::{address, too_much};
use crate::wallet::send::decimals;
use crate::wallet::state::shield_ui::{Kind, PoolFlow};
use crate::wallet::state::shield_ui::{SHIELD_HOME, SHIELD_REVIEW, SHIELD_WITHDRAW};
use crate::wallet::state::State;

const NOT_A_POOL_ADDRESS: &str = "That is not a whole nox1 pool address. Paste it again.";
const NOT_AN_ACCOUNT: &str = "That is not an Ethereum account: 0x and forty hex digits.";

/* Units of `asset` this account can spend, in all and in one payment;
 * None before the pool is read. */
fn spendable(state: &State, asset: &[u8; 20]) -> Option<(u64, u64)> {
    let view = state.shield_ui.pool.as_ref()?;
    let held = view.held.iter().find(|h| h.asset == *asset);
    Some(held.map_or((0, 0), |h| (h.spendable, h.one)))
}

/* The receiver of the form: a pool address for a payment, an account for
 * a withdrawal, this account when the field is left empty. */
fn receiver(state: &State, withdraw: bool) -> Result<([u8; 20], String), &'static str> {
    let to = state.shield_ui.to.as_str();
    if !withdraw {
        return pool_text_ok(to).then(|| ([0; 20], String::from(to))).ok_or(NOT_A_POOL_ADDRESS);
    }
    let account = if to.is_empty() { Some(state.acct.address) } else { address(to) };
    account.map(|a| (a, hex(&a))).ok_or(NOT_AN_ACCOUNT)
}

/// Ask the shield to prove the payment or the withdrawal typed on the form.
pub fn spend(state: &mut State) {
    let withdraw = state.shield_ui.screen == SHIELD_WITHDRAW;
    let asset = contract(state.shield_ui.asset);
    let amount = units_of(&state.shield_ui.amount, decimals(state.shield_ui.asset));
    let asked = amount.and_then(|a| receiver(state, withdraw).map(|r| (a, r)));
    let ((units, base), (receiver, to)) = match asked {
        Ok(asked) => match too_much(spendable(state, &asset), asked.0 .0) {
            Some(why) => return state.shield_ui.failure = Some(String::from(why)),
            None => asked,
        },
        Err(why) => return state.shield_ui.failure = Some(String::from(why)),
    };
    let own = match crate::wallet::accounts::ensure_settle(state) {
        Ok(pool) => hex(&pool.address),
        Err(why) => return state.shield_ui.failure = Some(String::from(why)),
    };
    let (kind, word) = if withdraw { (Kind::Withdraw, "withdraw") } else { (Kind::Send, "send") };
    state.shield_ui.again = None;
    let flow =
        PoolFlow { kind, asset, units, base, receiver, to: to.clone(), ..Default::default() };
    state.shield_ui.flow = flow;
    let (asset, units) = (hex(&asset), format!("{units}"));
    super::job::start(state, OP_POOL_SPEND, &[word, &asset, &units, &to, &own]);
}

/// Prove again what reverted (pool_again): read the pool, then the same
/// form, in one press; the reading's end starts the proof (pool_open).
pub fn again(state: &mut State) {
    let Some(form) = state.shield_ui.again.take() else { return };
    state.shield_ui.failure = None;
    if super::job::start(state, shield_wire::OP_POOL_SYNC, &[]) {
        state.shield_ui.again_reading = Some(form);
    }
}

/// The pool read for a transfer proved again: prove its form.
pub fn read_again(state: &mut State, form: u8) {
    if form == SHIELD_REVIEW {
        let waits =
            state.shield_ui.pool.as_ref().is_some_and(|v| v.held.iter().any(|h| h.pending > 0));
        if !waits {
            state.shield_ui.news = Some(String::from(super::pool_again::NOTHING_WAITS));
        }
        return insert(state);
    }
    state.shield_ui.screen = form;
    spend(state);
}

/// Ask the shield to insert what is pending, the first such asset first.
pub fn insert(state: &mut State) {
    let pending = state.shield_ui.pool.as_ref().and_then(|v| v.held.iter().find(|h| h.pending > 0));
    let Some(asset) = pending.map(|h| h.asset) else { return };
    let own = match crate::wallet::accounts::ensure_settle(state) {
        Ok(pool) => hex(&pool.address),
        Err(why) => return state.shield_ui.failure = Some(String::from(why)),
    };
    state.shield_ui.flow = PoolFlow { kind: Kind::Insert, asset, ..Default::default() };
    state.shield_ui.again = None;
    (state.shield_ui.screen, state.shield_ui.from) = (SHIELD_REVIEW, SHIELD_HOME);
    super::job::start(state, OP_POOL_SPEND, &["insert", &hex(&asset), &own]);
}

/// The answer of the proof job: kept only if it is one settle on the pool.
pub fn proved(state: &mut State, body: &str) {
    let pool = crate::wallet::chain::current().pool.as_ref().map(|p| p.address);
    let calls = calls_from(body)
        .and_then(|calls| settle_only(&calls, &pool.unwrap_or_default()).map(|()| calls));
    match (pool, calls) {
        (Some(_), Ok(calls)) => {
            (state.shield_ui.flow.calls, state.shield_ui.flow.at) = (calls, 0);
            state.shield_ui.flow.inserted = super::pool_again::inserted_from(body);
            next(state);
        }
        (_, Err(why)) => fail(state, why),
        (None, _) => fail(state, super::pool_plan::NO_PLAN),
    }
}
