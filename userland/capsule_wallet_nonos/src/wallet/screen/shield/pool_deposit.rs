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
/*
 * 04  SHIELD, a deposit into the depth 26 pool: the asset and the amount,
 * then each call of the deposit under review as it will be signed, with
 * the most its network fee can come to. The pool itself takes no fee.
 */

use alloc::format;

use nonos_app_skeleton::{EventOutcome, PaintBuffer};

use super::field::field;
use crate::wallet::etna::backdrop::Backdrop;
use crate::wallet::etna::frame::{begin, end};
use crate::wallet::etna::frame_spec::FrameSpec;
use crate::wallet::etna::parts::action::Weight;
use crate::wallet::etna::parts::fact::fact;
use crate::wallet::etna::tokens::{GAP, TEXT_3};
use crate::wallet::etna::wrap::wrapped;
use crate::wallet::etna::Role;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::send::asset_name;
use crate::wallet::shield::pool_flow;
use crate::wallet::state::shield_ui::{FIELD_AMOUNT, SHIELD_DEPOSIT};
use crate::wallet::state::State;

const LEAD: &str = "A deposit moves a public balance into a note only this wallet can \
     open. The pool takes exactly the amount: no fee. The deposit itself is public.";
const ASSETS: [&str; 3] = ["ETH", "NOX", "USDC"];

pub fn show(state: &State, fb: &mut PaintBuffer) {
    if state.shield_ui.screen != SHIELD_DEPOSIT {
        return super::pool_home::pool_home(state, fb);
    }
    hits::clear();
    let status = super::status::parts(state);
    let draft = state.shield_ui.flow.draft.as_ref();
    let open = super::pool_review::idle(state);
    let form = [("Review deposit", Weight::Primary, open)];
    let confirm = [("Confirm", Weight::Primary, true), ("Cancel", Weight::Secondary, true)];
    let footer: &[(&str, Weight, bool)] = if draft.is_some() { &confirm } else { &form };
    let spec = FrameSpec {
        number: "04",
        title: "Deposit",
        back: true,
        backdrop: Some(Backdrop::Deposit),
        failure: state.shield_ui.failure.as_deref().or(state.failure),
        footer,
        status: &status,
        scroll: state.scroll,
    };
    let mut l = begin(fb, &spec);
    let c = l.content;
    let mut y = c.y
        + wrapped(fb, c.x as i32, c.y as i32, c.w as i32, Role::Lead, LEAD, TEXT_3) as u32
        + GAP;
    if let Some(d) = draft {
        y += super::pool_review::review(state, fb, d, c.x, y, c.w);
    } else {
        let picked = Some(state.shield_ui.asset.min(2));
        y += super::chips::chips(fb, c, y, &ASSETS, picked, Press::Asset) + GAP;
        let name = format!("AMOUNT, {}", asset_name(state.shield_ui.asset));
        let (at, h) = field(fb, c, y, &name, &state.shield_ui.amount, "0.0", open);
        hits::put(Press::Field(FIELD_AMOUNT), at);
        y += h + GAP;
        if let Some(job) = state.shield_ui.waiting {
            y += fact(fb, c.x, y, c.w, "now", super::proving::doing(job.op));
        } else if !open {
            y += fact(fb, c.x, y, c.w, "now", "waiting for the network");
        }
    }
    hits::reach(y, state.scroll, l.content_bottom);
    end(fb, &spec, &mut l);
    super::edges::put(&l);
    let on: &[bool] = if draft.is_some() { &[true, true] } else { &[open] };
    super::edges::footer(&l, on);
}

pub fn footer(state: &mut State, n: u8) -> EventOutcome {
    if state.shield_ui.screen != SHIELD_DEPOSIT {
        return super::pool_home::footer(state, n);
    }
    state.shield_ui.failure = None;
    match (state.shield_ui.flow.draft.is_some(), n) {
        (true, 0) => pool_flow::confirm(state),
        (true, _) => state.shield_ui.flow = Default::default(),
        (false, 0) if super::pool_review::idle(state) => pool_flow::deposit(state),
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}
