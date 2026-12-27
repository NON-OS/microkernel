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

//! Notes on the Private side: what the pool holds for this account, asset
//! by asset, as notes that can be spent and payments waiting in the pool's
//! queue to be inserted, as the shield last read the pool's logs; then
//! deposit, withdraw, insert what waits, and read the pool again.

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::actions::actions;
use super::cells::pool;
use super::frame::begin;
use super::notes_rows::{facts, notes_of};
use super::notice::notice;
use super::table::{table, Cell};
use crate::wallet::look::ink::{DIM, SUB};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::Style;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::shield::pool_call::contract;
use crate::wallet::state::shield_ui::{SHIELD_DEPOSIT, SHIELD_REVIEW, SHIELD_WITHDRAW};
use crate::wallet::state::State;

const LEAD: &str = "The pool holds value as notes only this wallet can open. It takes no \
    fee, and nobody can pause it, change it or stop a withdrawal.";

/// Something of this account waits in the queue to be inserted.
pub fn pending(state: &State) -> bool {
    state.shield_ui.pool.as_ref().is_some_and(|v| v.held.iter().any(|h| h.pending > 0))
}

pub fn notes(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    plain(fb, c.x, c.y, Kind::Title, "Notes");
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, LEAD, SUB) + px(28);
    if let Some(why) = super::home_absent::absent(state) {
        super::home_absent::draw(fb, c.x, y, c.w * 56 / 100, why);
        return;
    }
    if let Some(why) = state.shield_ui.failure.as_deref() {
        let end = notice(fb, c.x, y, c.w, "Not done", why);
        hits::put(Press::Dismiss, Rect::new(c.x, y, c.w, end - y));
        y = end + px(20);
    }
    if let Some(why) = state.failure {
        let end = notice(fb, c.x, y, c.w, "Stopped before signing", why);
        hits::put(Press::Dismiss, Rect::new(c.x, y, c.w, end - y));
        y = end + px(20);
    }
    if let Some(news) = state.shield_ui.news.as_deref() {
        y += wrapped(fb, c.x, y, c.w, Kind::Body, news, crate::wallet::look::ink::SOFT) + px(20);
    }
    y = super::proving::proving(state, fb, c.x, y, c.w);
    y = super::notes_kept::kept(state, fb, c, y);
    let view = state.shield_ui.pool.as_ref();
    let cells: Vec<[Cell; 3]> = (0u8..3)
        .map(|a| {
            let [spend, wait] = pool(view, contract(a), a);
            [notes_of(state, a), spend, wait]
        })
        .collect();
    let rows: Vec<(&str, &[Cell])> =
        ["ETH", "NOX", "USDC"].iter().zip(&cells).map(|(n, c)| (*n, c.as_slice())).collect();
    let head = ["", "Notes", "Spendable", "Waiting"];
    y = table(fb, c.x, y, c.w, &[3, 2, 3, 3], &head, &rows) + px(20);
    for said in facts(state).into_iter().chain(super::notes_kept::none(state)) {
        y += wrapped(fb, c.x, y, c.w, Kind::Hint, &said, DIM) + px(4);
    }
    let idle = super::proving::idle(state) && state.shield_ui.waiting.is_none();
    let on = |ok: bool, s: Style| if ok { s } else { Style::Off };
    /* An insert proved and held, its review not on show, is reviewed again. */
    let again = state.shield_ui.screen == SHIELD_REVIEW && super::proving::stalled(state);
    let (first, ok) = match () {
        _ if again => ("Review again", true),
        _ if state.shield_ui.again.is_some() => ("Prove again", idle),
        _ => ("Insert waiting", idle && pending(state)),
    };
    let buttons = [
        (first, on(ok, Style::Primary), Press::Footer(0)),
        ("Deposit", on(idle, Style::Plain), Press::Go(SHIELD_DEPOSIT)),
        ("Withdraw", on(idle, Style::Plain), Press::Go(SHIELD_WITHDRAW)),
        ("Read again", on(idle, Style::Plain), Press::Footer(1)),
    ];
    actions(fb, c, &buttons, &[("Esc", "Back")]);
}
