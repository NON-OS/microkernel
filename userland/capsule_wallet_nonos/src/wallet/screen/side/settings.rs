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

//! Settings on either side: the network to read and send on, what is
//! known of the open account and how its requests leave, and the things
//! done to the key and beside it, each a row to press.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::chips::{chip_h, chips, chips_w};
use super::frame::begin;
use super::notice::notice;
use super::settings_rows::{facts, rows};
use crate::wallet::chain;
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, wrapped};
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::state::State;

const SUB: &str = "One set of words holds both sides, on Ethereum mainnet and on Sepolia. \
    Sepolia is the test network, where nothing has value.";

pub fn settings(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    plain(fb, c.x, c.y, Kind::Title, "Settings");
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, SUB, crate::wallet::look::ink::SUB) + px(28);
    if let Some(why) = state.failure {
        let end = notice(fb, c.x, y, c.w, "Not done", why);
        hits::put(Press::Dismiss, Rect::new(c.x, y, c.w, end - y));
        y = end + px(20);
    }
    let left = c.w * 56 / 100;
    let gap = px(48);
    plain(fb, c.x, y, Kind::Label, "Network");
    let top = y + line(Kind::Label) + px(10);
    let names = chain::NETWORKS.map(|n| n.name);
    chips(fb, c.x, top, &names, Some(chain::picked()), true, Press::Network);
    let under = top + chip_h() + px(28);
    facts(state, fb, Rect::new(c.x, under, left, 0));
    let x = c.x + left + gap;
    /* In a narrow window the names of the networks take the whole width, and
     * the second column starts under them. */
    let beside = if chips_w(&names) <= left { y } else { under };
    rows(state, fb, Rect::new(x, beside, c.w.saturating_sub(left + gap), 0));
}
