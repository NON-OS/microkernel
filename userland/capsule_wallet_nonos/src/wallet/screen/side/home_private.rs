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

//! Home of the Private side: the wolf, the pool balance as it was read,
//! the three things done from here, and each coin's private, waiting and
//! public figures. Words LONEWOLF does not restore are said first.

use nonos_app_skeleton::PaintBuffer;

use super::cells::{figure as shown, pool, public};
use super::figure::{figure, Figure};
use super::frame::begin;
use super::table::table;
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{px, wrapped};
use crate::wallet::look::shapes::{button, button_h, Style};
use crate::wallet::look::wolf::{extent, fit, wolf};
use crate::wallet::screen::amounts;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::shield::pool_call::contract;
use crate::wallet::state::agree::seen;
use crate::wallet::state::shield_ui::SHIELD_DEPOSIT;
use crate::wallet::state::State;

pub fn home_private(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    let w = c.w * 56 / 100;
    if let Some(why) = super::home_absent::absent(state) {
        let y = super::home_absent::draw(fb, c.x, c.y, w, why);
        let r = button(fb, c.x, y + px(30), "Receive", Style::Plain);
        hits::put(Press::Receive, r);
        let (size, step) = fit(c.w * 42 / 100, px(290));
        let (ww, _) = extent(size, step);
        if crate::wallet::look::scroll::shift() == 0 {
            wolf(fb, c.x + c.w - ww + px(20), px(20), size, step);
        }
        return;
    }
    let view = state.shield_ui.pool.as_ref();
    let rows = [0u8, 1, 2].map(|a| (a, pool(view, contract(a), a)));
    let read = view.is_some_and(|v| v.read_to.is_some());
    let split = state.agree.split.as_ref();
    let f = Figure {
        over: "Private balance",
        value: shown(&rows[0].1[0]),
        unit: "ETH",
        seen: seen(read, state.agree.pool, split.is_some()),
        sub: "Nobody can see on the chain that this money is yours. A deposit shows \
            which account paid it in, and how much.",
    };
    let mut y = figure(fb, c.x, c.y, w, &f) + px(28);
    let send = if split.is_some() { Style::Off } else { Style::Primary };
    let mut x = c.x;
    for (label, style, press) in [
        ("Send", send, Press::Send),
        ("Receive", Style::Plain, Press::Receive),
        ("Make private", Style::Plain, Press::Go(SHIELD_DEPOSIT)),
        ("Pool details", Style::Plain, Press::Shield),
    ] {
        let r = button(fb, x, y, label, style);
        if style != Style::Off {
            hits::put(press, r);
        }
        x += r.w + px(12);
    }
    y += button_h() + px(36);
    /* The wolf right of the figure, above whatever follows the buttons, and
     * left out where larger words bring the buttons to it. */
    let (size, step) = fit(c.w * 42 / 100, y.saturating_sub(px(20) + px(36)));
    let (ww, _) = extent(size, step);
    let left = (c.x + c.w + px(20)).saturating_sub(ww);
    if crate::wallet::look::scroll::shift() == 0 && x <= left {
        wolf(fb, left, px(20), size, step);
    }
    y = super::notices::notices(state, fb, c.x, y, c.w, true);
    if let Some(s) = split {
        super::split::split(fb, c.x, y, c.w, s);
        return;
    }
    let publics =
        [public(amounts::eth(state)), public(amounts::nox(state)), public(amounts::usdc(state))];
    let names = ["ETH", "NOX", "USDC"];
    let mut cells = alloc::vec::Vec::new();
    for ((a, [spend, wait]), p) in rows.into_iter().zip(publics) {
        cells.push((names[usize::from(a)], [spend, wait, p]));
    }
    let shown_rows: alloc::vec::Vec<(&str, &[super::table::Cell])> =
        cells.iter().map(|(n, c)| (*n, c.as_slice())).collect();
    let head = ["", "Private", "Waiting to enter", "Public"];
    y = table(fb, c.x, y, c.w, &[12, 10, 10, 10], &head, &shown_rows) + px(20);
    let public_seen = seen(state.reads.balance_ready, state.agree.public, false);
    let line = alloc::format!("Public: {}", crate::wallet::state::agree::words(public_seen));
    wrapped(fb, c.x, y, c.w, Kind::Hint, &line, crate::wallet::look::ink::DIM);
}
