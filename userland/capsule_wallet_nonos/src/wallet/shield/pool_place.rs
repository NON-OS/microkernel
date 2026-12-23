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
//! Where calls under way are shown and what leaving does to them. A proof
//! takes minutes, so it survives a walk through other screens: its call is
//! reviewed on the form of its kind when the Shield is next up.

use crate::wallet::state::shield_ui::{
    Kind, SHIELD_DEPOSIT, SHIELD_REVIEW, SHIELD_SEND, SHIELD_WITHDRAW,
};
use crate::wallet::state::State;

/// The screen that reviews calls of `kind`.
pub fn screen(kind: Kind) -> u8 {
    match kind {
        Kind::Deposit => SHIELD_DEPOSIT,
        Kind::Send => SHIELD_SEND,
        Kind::Withdraw => SHIELD_WITHDRAW,
        Kind::Insert | Kind::Claim => SHIELD_REVIEW,
    }
}

/// A screen was left: calls neither being proved nor sent are dropped.
pub fn left(state: &mut State) {
    if !crate::wallet::send::awaiting(state) && state.shield_ui.waiting.is_none() {
        state.shield_ui.flow = Default::default();
    }
}

/// Calls are held with none under review and none on the way: a review
/// the network refused, or a proof that ended while the Shield was away.
pub fn stalled(state: &State) -> bool {
    let flow = &state.shield_ui.flow;
    let unseen = !flow.calls.is_empty() && flow.draft.is_none();
    unseen && !crate::wallet::send::awaiting(state) && !crate::wallet::act::running(state)
}

/// Review the held call again, on fresh readings of the network.
pub fn resume(state: &mut State) {
    if stalled(state) {
        super::pool_flow::next(state);
    }
}
