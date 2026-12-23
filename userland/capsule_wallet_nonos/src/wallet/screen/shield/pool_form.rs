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
/*
 * 04  SHIELD on the depth 26 pool: the form of a deposit, a private
 * payment or a withdrawal, then each call of it under review as it will
 * be signed, with the most its network fee can come to. The pool itself
 * takes no fee, and this account sends every call itself.
 */

use nonos_app_skeleton::{EventOutcome, PaintBuffer};

use crate::wallet::etna::backdrop::Backdrop;
use crate::wallet::etna::frame::{begin, end};
use crate::wallet::etna::frame_spec::FrameSpec;
use crate::wallet::etna::parts::action::Weight;
use crate::wallet::etna::tokens::{GAP, TEXT_3};
use crate::wallet::etna::wrap::wrapped;
use crate::wallet::etna::Role;
use crate::wallet::screen::hits;
use crate::wallet::shield::{pool_flow, pool_place, pool_spend};
use crate::wallet::state::shield_ui::*;
use crate::wallet::state::State;

const DEPOSIT: &str = "A deposit moves a public balance into a note only this wallet can \
     open. The pool takes exactly the amount: no fee. The deposit itself is public.";
const SEND: &str = "A private payment moves value inside the pool to another pool address. \
     The chain shows that a payment was made, not who was paid or how much.";
const WITHDRAW: &str = "A withdrawal pays an Ethereum account out of the pool. The account \
     and the amount are public; which notes paid for it is not.";

const INSERT: &str = "Deposits and payments wait in a queue of the pool. An insert proves \
     them into its tree, and from then on this account can spend them.";

/* The title, the lead and the press of the form that is up. */
fn form(screen: u8) -> Option<(&'static str, &'static str, &'static str)> {
    match screen {
        SHIELD_DEPOSIT => Some(("Deposit", DEPOSIT, "Review deposit")),
        SHIELD_SEND => Some(("Send privately", SEND, "Prove payment")),
        SHIELD_WITHDRAW => Some(("Withdraw", WITHDRAW, "Prove withdrawal")),
        SHIELD_REVIEW => Some(("Insert pending", INSERT, "Proving")),
        _ => None,
    }
}

pub fn show(state: &State, fb: &mut PaintBuffer) {
    let Some((title, lead, press)) = form(state.shield_ui.screen) else {
        return crate::wallet::screen::side::notes::notes(state, fb);
    };
    /* A call under review, and the private payment's form, are on the
     * new frame; the deposit, withdrawal and insert forms are not yet. */
    if let Some(d) = state.shield_ui.flow.draft.as_ref() {
        return crate::wallet::screen::side::review_private::review_private(state, fb, d);
    }
    if state.shield_ui.screen == SHIELD_SEND {
        return crate::wallet::screen::side::send_private::send_private(state, fb);
    }
    if state.shield_ui.screen == SHIELD_REVIEW {
        return crate::wallet::screen::side::notes::notes(state, fb);
    }
    hits::clear();
    let status = super::status::parts(state);
    let open = super::pool_review::idle(state);
    let stalled = pool_place::stalled(state);
    let ask = [(if stalled { "Review again" } else { press }, Weight::Primary, open || stalled)];
    let spec = FrameSpec {
        number: "04",
        title,
        back: true,
        backdrop: Some(Backdrop::Deposit),
        failure: state.shield_ui.failure.as_deref().or(state.failure),
        footer: &ask,
        status: &status,
        scroll: state.scroll,
    };
    let mut l = begin(fb, &spec);
    let c = l.content;
    let mut y = c.y
        + wrapped(fb, c.x as i32, c.y as i32, c.w as i32, Role::Lead, lead, TEXT_3) as u32
        + GAP;
    y += super::pool_fields::fields(state, fb, c, y, open);
    hits::reach(y, state.scroll, l.content_bottom);
    end(fb, &spec, &mut l);
    super::edges::put(&l);
    super::edges::footer(&l, &[open || stalled]);
}

pub fn footer(state: &mut State, n: u8) -> EventOutcome {
    let screen = state.shield_ui.screen;
    if form(screen).is_none() {
        return super::pool_home::footer(state, n);
    }
    state.shield_ui.failure = None;
    match (state.shield_ui.flow.draft.is_some(), n) {
        (true, 0) => return crate::wallet::event::hold_sign::start(state),
        (true, _) => state.shield_ui.flow = Default::default(),
        (false, 0) if pool_place::stalled(state) => pool_place::resume(state),
        (false, 0) if !super::pool_review::idle(state) => return EventOutcome::Idle,
        (false, 0) if screen == SHIELD_DEPOSIT => pool_flow::deposit(state),
        (false, 0) if screen != SHIELD_REVIEW => pool_spend::spend(state),
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}
