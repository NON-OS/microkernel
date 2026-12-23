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
 * Swap: what goes in, what comes back, and every term of the trade in full
 * before anything is signed. The quote is the pool's own reading or nothing
 * at all; a trade with no price says so rather than showing zero. Once
 * there is one, what goes in, who receives and the most it can cost stand
 * by the button, as on every review.
 */

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::terms::{pinned, terms, warning};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::look::shapes::Style;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::screen::side::actions::actions;
use crate::wallet::screen::side::chips::{chip_h, chips};
use crate::wallet::screen::side::field::{amount, AmountBox};
use crate::wallet::screen::side::notice::notice;
use crate::wallet::screen::side::pinned::waits;
use crate::wallet::screen::side::review_box::{review_box, signed, Room};
use crate::wallet::send::hold::Hold;
use crate::wallet::state::State;
use crate::wallet::swap::{count, token};

const LEAD: &str = "A swap is a public trade on Ethereum mainnet. Type an amount; the \
     rate, price impact and minimum received are shown before you sign.";

pub fn show(state: &State, fb: &mut PaintBuffer) {
    let c = crate::wallet::screen::side::frame::begin(state, fb);
    plain(fb, c.x, c.y, Kind::Title, "Swap");
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, LEAD, crate::wallet::look::ink::SUB) + px(20);
    let pinned = pinned(state);
    y = pinned.as_ref().map_or(y, |p| p.first(fb, c, y));
    if let Some(why) = super::click::failure(state) {
        let end = notice(fb, c.x, y, c.w, "No price", why);
        hits::put(Press::Dismiss, Rect::new(c.x, y, c.w, end - y));
        y = end + px(20);
    }
    let names: Vec<&str> = (0..count()).map(|i| token(i).symbol).collect();
    let typed = super::terms::typed(state);
    let pay = AmountBox { value: &typed, focused: true, coins: &names, picked: state.swap.from };
    y = amount(fb, c.x, y, c.w, &pay, Press::Field(0)) + px(20);
    plain(fb, c.x, y, Kind::Label, "Receive");
    y += line(Kind::Label) + px(8);
    chips(fb, c.x, y, &names, Some(state.swap.to), true, Press::Pick);
    y += chip_h() + px(20);
    if let Some(p) = &pinned {
        if let Some(why) = warning(state) {
            y = notice(fb, c.x, y, c.w, "High price impact", why) + px(20);
        }
        let (got, rows) = terms(state);
        let room = Room { x: c.x, y, w: c.w, bottom: p.bottom(c) };
        review_box(fb, &room, &got, signed(Hold::default()), &rows);
        p.foot(fb, c);
    }
    let on = state.swap.quote.ready && !waits();
    let style = if on { Style::Primary } else { Style::Off };
    let act = [(super::click::action(state), style, Press::Footer(0))];
    actions(fb, c, &act, &[("Esc", "Back")]);
}
