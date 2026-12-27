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
//! A deposit into the depth 26 pool. The shield service makes the calls;
//! the wallet checks each against what it asked for (pool_check), reviews
//! it on fresh network reads like any payment, signs it on Confirm, and
//! moves to the next call only when the receipt of the last says it held.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use shield_wire::{hex, OP_POOL_DEPOSIT};

use super::pool_check::deposit_ok;
use super::pool_plan::{calls_from, cost_from, NO_PLAN};
use super::pool_units::units_of;
use crate::wallet::act::Purpose;
use crate::wallet::send::decimals;
use crate::wallet::state::shield_ui::Kind;
use crate::wallet::state::shield_ui::{SHIELD_HOME, SHIELD_REVIEW};
use crate::wallet::state::State;

/// Ask the shield for the calls of the deposit typed on the form.
pub fn deposit(state: &mut State) {
    let ui = &mut state.shield_ui;
    let (units, base) = match units_of(&ui.amount, decimals(ui.asset)) {
        Ok(amount) => amount,
        Err(why) => return ui.failure = Some(String::from(why)),
    };
    let asset = super::pool_call::contract(ui.asset);
    (ui.flow, ui.again) = (Default::default(), None);
    (ui.flow.asset, ui.flow.units, ui.flow.base) = (asset, units, base);
    super::job::start(state, OP_POOL_DEPOSIT, &[&hex(&asset), &format!("{units}")]);
}

fn checked(state: &State, body: &str) -> Result<Vec<super::pool_plan::CallHead>, &'static str> {
    let pool = crate::wallet::chain::current().pool.as_ref().ok_or(NO_PLAN)?;
    let flow = &state.shield_ui.flow;
    let calls = calls_from(body)?;
    deposit_ok(&calls, &pool.address, &flow.asset, flow.base, cost_from(body)?)?;
    Ok(calls)
}

/// The answer of the deposit job: kept only if it is the deposit asked.
pub fn planned(state: &mut State, body: &str) {
    match checked(state, body) {
        Ok(calls) => {
            (state.shield_ui.flow.calls, state.shield_ui.flow.at) = (calls, 0);
            next(state);
        }
        Err(why) => fail(state, why),
    }
}

/* Review the next call on fresh readings of the network. */
pub(super) fn next(state: &mut State) {
    state.shield_ui.screen = super::pool_place::screen(state.shield_ui.flow.kind);
    let reviewed =
        super::pool_call::plan(state).and_then(|p| crate::wallet::act::review_plan(state, p));
    if let Err(why) = reviewed {
        fail(state, why);
    }
}

pub(super) fn fail(state: &mut State, why: &'static str) {
    state.shield_ui.flow = Default::default();
    if state.shield_ui.screen == SHIELD_REVIEW {
        state.shield_ui.screen = SHIELD_HOME;
    }
    state.shield_ui.failure = Some(String::from(why));
}

/// Sign the call under review and send it, once.
pub fn confirm(state: &mut State) {
    let Some(draft) = state.shield_ui.flow.draft.clone() else { return };
    match crate::wallet::send::sign_draft(state, &draft, b"SHIELD") {
        Ok(()) => {
            state.failure = None;
            crate::wallet::act::broadcast(state, Purpose::Shield);
        }
        Err(why) => fail(state, why),
    }
}

/// The receipt of the call last sent: on to the next, or done, or stopped.
pub fn landed(state: &mut State, ok: bool) {
    let (at, calls) = (state.shield_ui.flow.at, state.shield_ui.flow.calls.len());
    if calls == 0 {
        return;
    }
    if !ok {
        if state.shield_ui.flow.kind == Kind::Claim {
            fail(state, super::pool_claim::REVERTED);
            state.shield_ui.news = state.shield_ui.failure.take();
            return super::pool_open::read(state);
        }
        let kind = state.shield_ui.flow.kind;
        fail(state, super::pool_again::reverted(kind));
        state.shield_ui.again = super::pool_again::again_on(kind);
        return;
    }
    if at + 1 < calls {
        state.shield_ui.flow.at = at + 1;
        return next(state);
    }
    let news = match state.shield_ui.flow.kind {
        Kind::Deposit => "Deposit confirmed. It shows as pending until it is inserted.",
        Kind::Send => "Private payment confirmed. Only its receiver can read it.",
        /* The pool keeps a payout its account refused, so this is not said
         * to be paid before the pool was asked. */
        Kind::Withdraw => {
            let flow = &state.shield_ui.flow;
            state.shield_ui.owed.settled = Some((flow.receiver, flow.asset));
            super::pool_claim::READING
        }
        Kind::Claim => super::pool_claim::PAID,
        Kind::Insert => super::pool_again::inserted_said(state.shield_ui.flow.inserted),
    };
    state.shield_ui.flow = Default::default();
    state.shield_ui.amount.clear();
    state.shield_ui.to.clear();
    state.shield_ui.screen = SHIELD_HOME;
    state.shield_ui.news = Some(String::from(news));
    super::pool_open::read(state);
}
