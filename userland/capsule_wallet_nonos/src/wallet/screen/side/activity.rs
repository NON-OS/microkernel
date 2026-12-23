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

//! Activity on either side: each transaction the open account sent from
//! this computer since the wallet was opened, newest first, with what
//! it did, who it paid and what became of it. Pool calls leave from this account too, so
//! the Private side lists the same; received payments are not listed, as
//! the wallet reads balances, not each payment.

use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::actions::actions;
use super::activity_rows::{ago, fate, fee, id, to, what};
use super::frame::begin;
use crate::wallet::look::ink::{DIM, ROW_LINE, SOFT, SUB, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, right, text, width, wrapped};
use crate::wallet::look::shapes::rule;
use crate::wallet::send::sent::Sent;
use crate::wallet::state::State;

const LEAD: &str = "What this account sent from this computer since the wallet was opened. \
    Payments it received show in its balances, not here.";
const NONE: &str = "Nothing has been sent from this account since the wallet was opened.";

/// The open account's transactions on this network, newest first.
pub fn listed(state: &State) -> Vec<&Sent> {
    let (chain, me) = (crate::wallet::chain::current().id, state.acct.address);
    let mut out: Vec<&Sent> =
        state.broadcast.sent.list.iter().filter(|s| s.chain == chain && s.from == me).collect();
    out.sort_by(|a, b| b.at_ms.cmp(&a.at_ms));
    out
}

pub fn activity(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    plain(fb, c.x, c.y, Kind::Title, "Activity");
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, LEAD, SUB) + px(28);
    let rows = listed(state);
    if rows.is_empty() {
        wrapped(fb, c.x, y, c.w, Kind::Body, NONE, SOFT);
    }
    let now = nonos_libc::mk_uptime_ms();
    for s in rows {
        y = row(fb, c, y + px(11), s, now) + px(11);
        rule(fb, c.x, y, c.w, ROW_LINE);
    }
    actions(fb, c, &[], &[("Esc", "Back")]);
}

/* What and its fate, who and when, the fee, the id; the y under them. A
 * pair that does not fit one line is set on two. */
fn row(fb: &mut PaintBuffer, c: Rect, mut y: u32, s: &Sent, now: i64) -> u32 {
    let lead = [(what(&s.did), fate(s.fate)), (to(&s.did.to), ago(s.at_ms, now))];
    for ((left, end), (kind, ink, dim)) in
        lead.iter().zip([(Kind::Row, TEXT, SOFT), (Kind::Hint, SOFT, DIM)])
    {
        text(fb, c.x, y, kind, left, ink);
        if width(kind, left) + px(24) + width(kind, end) > c.w {
            y += line(kind);
            text(fb, c.x, y, kind, end, dim);
        } else {
            right(fb, c.x + c.w, y, kind, end, dim);
        }
        y += line(kind);
    }
    for words in [fee(&s.did), id(&s.hash)] {
        y += wrapped(fb, c.x, y, c.w, Kind::Hint, &words, DIM);
    }
    y
}
