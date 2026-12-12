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
 * 04  SHIELD on a network with the depth 26 pool: what the pool holds for
 * this account, asset by asset, as the shield service last read it from
 * the logs of the pool, the three things to do with it, and the presses
 * that insert what is pending and read the pool again.
 */

use alloc::format;

use nonos_app_skeleton::{EventOutcome, PaintBuffer};

use crate::wallet::etna::backdrop::Backdrop;
use crate::wallet::etna::frame::{begin, end};
use crate::wallet::etna::frame_spec::FrameSpec;
use crate::wallet::etna::parts::action::Weight;
use crate::wallet::etna::parts::fact::fact;
use crate::wallet::etna::tokens::{GAP, TEXT_3};
use crate::wallet::etna::wrap::wrapped;
use crate::wallet::etna::Role;
use crate::wallet::screen::hits;
use crate::wallet::shield::pool_view::bundlers_serve;
use crate::wallet::state::State;

const LEAD: &str = "The shielded pool holds value as notes only this wallet can open. \
     It takes no fee, and nobody can pause it, change it or stop a withdrawal.";

pub fn pool_home(state: &State, fb: &mut PaintBuffer) {
    hits::clear();
    let status = super::status::parts(state);
    let idle = state.shield_ui.waiting.is_none();
    let pending = idle && pending(state);
    let footer = [
        ("Insert pending", Weight::Primary, pending),
        ("Read the pool again", Weight::Secondary, idle),
    ];
    let spec = FrameSpec {
        number: "04",
        title: "Shield",
        back: true,
        backdrop: Some(Backdrop::Deposit),
        failure: state.shield_ui.failure.as_deref(),
        footer: &footer,
        status: &status,
        scroll: state.scroll,
    };
    let mut l = begin(fb, &spec);
    let c = l.content;
    let mut y = c.y
        + wrapped(fb, c.x as i32, c.y as i32, c.w as i32, Role::Lead, LEAD, TEXT_3) as u32
        + GAP;
    if let Some(news) = &state.shield_ui.news {
        y += wrapped(fb, c.x as i32, y as i32, c.w as i32, Role::Lead, news, TEXT_3) as u32 + GAP;
    }
    y = super::proving_job::job(fb, &state.shield_ui, c, y);
    y += super::home_parts::actions(fb, c, y) + GAP;
    y += super::pool_rows::balances(state, fb, c, y) + GAP;
    if let Some(view) = &state.shield_ui.pool {
        if let Some(block) = view.read_to {
            y += fact(fb, c.x, y, c.w, "read to block", &format!("{block}"));
        }
        y += fact(fb, c.x, y, c.w, "payments waiting", &format!("{}", view.waiting));
        let by = if bundlers_serve(view) { "your account or a bundler" } else { "your account" };
        y += fact(fb, c.x, y, c.w, "withdrawals sent by", by);
    }
    hits::reach(y, state.scroll, l.content_bottom);
    end(fb, &spec, &mut l);
    super::edges::put(&l);
    super::edges::footer(&l, &[pending, idle]);
}

/* Something of this account waits to be inserted before it can be spent. */
fn pending(state: &State) -> bool {
    state.shield_ui.pool.as_ref().is_some_and(|v| v.held.iter().any(|h| h.pending > 0))
}

/* Insert proves what is pending in; the other press reads the pool again. */
pub fn footer(state: &mut State, n: u8) -> EventOutcome {
    if state.shield_ui.waiting.is_some() {
        return EventOutcome::Idle;
    }
    state.shield_ui.failure = None;
    state.shield_ui.news = None;
    match n {
        0 if pending(state) => crate::wallet::shield::pool_spend::insert(state),
        0 => return EventOutcome::Idle,
        _ => crate::wallet::shield::pool_open::ensure(state),
    }
    EventOutcome::Repaint
}
