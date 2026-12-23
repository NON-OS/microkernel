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

//! The two lists of Settings: the facts of the open account, a name and
//! its value to a row, and the rows that open what is done to the key.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::chain;
use crate::wallet::etna::groups::shortened;
use crate::wallet::look::ink::{DIM, OFF, ROW_LINE, SOFT, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, right, text, width, wrapped, wrapped_h};
use crate::wallet::look::shapes::rule;
use crate::wallet::net::last_read::read_line;
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::screen::receive_address::address_text;
use crate::wallet::screen::settings::{here, ROWS};
use crate::wallet::state::State;

fn row_h() -> u32 {
    line(Kind::Row).max(line(Kind::Label)) + px(18)
}

/// The account's facts in `c`'s width from its top; the y under them.
pub fn facts(state: &State, fb: &mut PaintBuffer, c: Rect) -> u32 {
    let account = if state.acct.address_ready {
        shortened(&address_text(state))
    } else {
        String::from("none yet")
    };
    let key =
        if state.vault.saved { "sealed to this machine" } else { "in memory, gone at reboot" };
    let now = nonos_libc::mk_uptime_ms();
    let pairs = [
        ("Account", account),
        ("Key", String::from(key)),
        ("Requests go over", String::from(crate::wallet::net::route_value(state.net.link.route))),
        ("RPC host", String::from(chain::host_shown(chain::rpc_host()))),
        ("Mainnet, last read", read_line(state.net.last_read[0], now)),
        ("Sepolia, last read", read_line(state.net.last_read[1], now)),
        ("Chain id", format!("{}", chain::current().id)),
    ];
    let mut y = c.y;
    for (name, value) in &pairs {
        let top = y + (row_h() - line(Kind::Row)) / 2;
        text(fb, c.x, top, Kind::Row, name, DIM);
        /* A value that does not fit beside its name goes under it. */
        if width(Kind::Row, name) + px(24) + width(Kind::Row, value) <= c.w {
            right(fb, c.x + c.w, top, Kind::Row, value, SOFT);
        } else {
            y += wrapped(fb, c.x, top + line(Kind::Row), c.w, Kind::Row, value, SOFT);
        }
        y += row_h();
        rule(fb, c.x, y, c.w, ROW_LINE);
    }
    y
}

/// The rows that open the key's screens and the rest, those the network
/// picked has a contract for, each a press of
/// `Press::Row(i)` when it can be used; the y under them.
pub fn rows(state: &State, fb: &mut PaintBuffer, c: Rect) -> u32 {
    plain(fb, c.x, c.y, Kind::Label, "Keys and more");
    let mut y = c.y + line(Kind::Label) + px(10);
    rule(fb, c.x, y, c.w, TEXT);
    let open = state.acct.address_ready;
    let words = state.acct.words == crate::wallet::state::WORDS_HELD;
    let usable = [open, true, true, open, open, open, open && words, true, open];
    for (i, name) in ROWS.iter().enumerate().filter(|(i, _)| here(*i)) {
        let on = usable[i];
        let top = y + (row_h() - line(Kind::Row)) / 2;
        let words = c.w.saturating_sub(px(28));
        let h = row_h() + wrapped_h(words, Kind::Row, name).saturating_sub(line(Kind::Row));
        wrapped(fb, c.x, top, words, Kind::Row, name, if on { TEXT } else { OFF });
        right(fb, c.x + c.w, top, Kind::Row, "\u{203a}", if on { DIM } else { OFF });
        if on {
            hits::put(Press::Row(i as u8), Rect::new(c.x, y, c.w, h));
        }
        y += h;
        rule(fb, c.x, y, c.w, ROW_LINE);
    }
    y
}
