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
/* The fields of a pool form: the asset, whom it pays where it pays
 * someone, the amount, what the account can spend, and the job that runs. */

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::field::field;
use crate::wallet::etna::parts::fact::fact;
use crate::wallet::etna::tokens::GAP;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::send::{asset_name, decimals};
use crate::wallet::shield::pool_amount::{shown, UNREAD};
use crate::wallet::shield::pool_call::contract;
use crate::wallet::state::shield_ui::*;
use crate::wallet::state::State;

const ASSETS: [&str; 3] = ["ETH", "NOX", "USDC"];

/* What the account can spend of the picked asset, as the pool was read. */
fn spendable(state: &State) -> alloc::string::String {
    let asset = contract(state.shield_ui.asset);
    let held = state.shield_ui.pool.as_ref().map(|v| v.held.iter().find(|h| h.asset == asset));
    let text = match held {
        Some(Some(h)) => {
            h.unit.and_then(|unit| shown(h.spendable, unit, decimals(state.shield_ui.asset), 6))
        }
        Some(None) => Some(alloc::string::String::from("0")),
        None => None,
    };
    let name = asset_name(state.shield_ui.asset);
    text.map_or(alloc::string::String::from(UNREAD), |t| format!("{t} {name}"))
}

/* Draws the fields from `y` down and returns the height used. */
pub(super) fn fields(state: &State, fb: &mut PaintBuffer, c: Rect, y: u32, open: bool) -> u32 {
    let ui = &state.shield_ui;
    if ui.screen == SHIELD_REVIEW {
        return super::proving_job::job(fb, ui, c, y) - y;
    }
    let deposit = ui.screen == SHIELD_DEPOSIT;
    let mut h = super::chips::chips(fb, c, y, &ASSETS, Some(ui.asset.min(2)), Press::Asset) + GAP;
    if !deposit {
        let (name, hint) = if ui.screen == SHIELD_SEND {
            ("TO, A NOX1 POOL ADDRESS", "paste the address")
        } else {
            ("TO, AN ETHEREUM ACCOUNT", "this account")
        };
        let (at, used) = field(fb, c, y + h, name, &ui.to, hint, open && ui.focus == FIELD_TO);
        hits::put(Press::Field(FIELD_TO), at);
        h += used + GAP;
    }
    let name = format!("AMOUNT, {}", asset_name(ui.asset));
    let focused = open && (deposit || ui.focus == FIELD_AMOUNT);
    let (at, used) = field(fb, c, y + h, &name, &ui.amount, "0.0", focused);
    hits::put(Press::Field(FIELD_AMOUNT), at);
    h += used + GAP;
    if !deposit {
        h += fact(fb, c.x, y + h, c.w, "can be spent", &spendable(state));
    }
    if ui.waiting.is_some() {
        return super::proving_job::job(fb, ui, c, y + h) - y;
    }
    if !open && !crate::wallet::shield::pool_place::stalled(state) {
        h += fact(fb, c.x, y + h, c.w, "now", "waiting for the network");
    }
    h
}
