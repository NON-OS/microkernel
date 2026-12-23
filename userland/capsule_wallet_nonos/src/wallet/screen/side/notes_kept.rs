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

//! What the pool keeps for accounts that refused a payout, on Notes: each
//! with its exact amount, its coin and its account, and a press that claims
//! it. Nothing is said of a payout before the pool was asked.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::look::ink::{DIM, ROW_LINE, SOFT, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, text, wrapped, wrapped_h};
use crate::wallet::look::shapes::{button, button_h, button_w, rule, Style};
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::shield::pool_claim::{coin, sum};
use crate::wallet::shield::pool_owed::Kept;
use crate::wallet::state::State;

const HEAD: &str = "Kept in the pool";
const LEAD: &str = "These accounts did not take what the pool paid them, so the pool keeps it. \
    Anyone may send the claim, and the money still goes only to the account named.";
const NONE: &str = "The pool keeps no refused payout for the accounts of this wallet, nor for any \
    account it withdrew to.";
const ASKING: &str = "Whether the pool keeps a payout an account refused is not read yet.";

/// What is known when no payout is listed, in a line under the figures.
pub fn none(state: &State) -> Option<String> {
    let owed = &state.shield_ui.owed;
    match (&owed.read, &owed.failed) {
        (Some(o), _) if o.list.is_empty() => Some(String::from(NONE)),
        (Some(_), _) => None,
        (None, Some(why)) => {
            Some(format!("Whether the pool keeps a payout an account refused is not known. {why}"))
        }
        (None, None) => state.shield_ui.pool.as_ref().map(|_| String::from(ASKING)),
    }
}

/// The payouts from `y`, over the figures; the y under them, or `y`.
pub fn kept(state: &State, fb: &mut PaintBuffer, c: Rect, mut y: u32) -> u32 {
    let Some(list) = state.shield_ui.owed.read.as_ref().filter(|o| !o.list.is_empty()) else {
        return y;
    };
    let said = |fb: &mut PaintBuffer, y: u32, words: &str| {
        y + wrapped(fb, c.x, y, c.w, Kind::Hint, words, DIM) + px(4)
    };
    plain(fb, c.x, y, Kind::Label, HEAD);
    y += line(Kind::Label) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Body, LEAD, SOFT) + px(12);
    rule(fb, c.x, y, c.w, ROW_LINE);
    let idle = super::proving::idle(state);
    let mut unnamed = 0;
    for (i, k) in list.list.iter().enumerate() {
        match coin(k) {
            Some(coin) => y = row(fb, c, y, (i as u8, k, coin), idle),
            None => unnamed += 1,
        }
    }
    y += px(10);
    if unnamed > 0 {
        let words = format!("The pool also keeps {} this wallet does not name.", coins(unnamed));
        y = said(fb, y, &words);
    }
    if list.more > 0 {
        y = said(fb, y, &format!("{} more are not listed here.", list.more));
    }
    y + px(18)
}

/// The same on the home of the Private side: how many, and where to claim.
pub fn home(state: &State) -> Option<String> {
    let owed = state.shield_ui.owed.read.as_ref()?;
    let n = owed.list.len() + owed.more as usize;
    let many = match n {
        0 => return None,
        1 => String::from("The pool keeps a payout its account did not take."),
        n => format!("The pool keeps {n} payouts their accounts did not take."),
    };
    Some(format!("{many} Pool details lists what is kept and claims it."))
}

fn coins(n: u32) -> String {
    match n {
        1 => String::from("1 payout in a coin"),
        n => format!("{n} payouts in coins"),
    }
}

/* The amount over the whole account, and the press at the right. */
fn row(fb: &mut PaintBuffer, c: Rect, y: u32, (i, k, coin): (u8, &Kept, u8), idle: bool) -> u32 {
    let press = button_w("Claim");
    let w = c.w.saturating_sub(press + px(24));
    let account = format!("For {}", checksummed_text(&k.to));
    let words = line(Kind::Row) + wrapped_h(w, Kind::Hint, &account);
    let h = words.max(button_h());
    let top = y + px(12) + (h - words) / 2;
    text(fb, c.x, top, Kind::Row, &sum(coin, k.amount), TEXT);
    wrapped(fb, c.x, top + line(Kind::Row), w, Kind::Hint, &account, DIM);
    let style = if idle { Style::Plain } else { Style::Off };
    let at = y + px(12) + (h - button_h()) / 2;
    let r = button(fb, c.x + c.w - press, at, "Claim", style);
    if idle {
        hits::put(Press::Claim(i), r);
    }
    let y = y + h + px(24);
    rule(fb, c.x, y, c.w, ROW_LINE);
    y
}
