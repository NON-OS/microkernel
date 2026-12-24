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

//! Activity on either side: what the open account sent and what it
//! received, on the Private side also what that side's own account sent, newest first, with what became of it and where a row came from
//! when this wallet did not make it itself. The list is the wallet's sealed
//! history (history/); above it stands whether this computer keeps it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::actions::actions;
use super::activity_payout;
use super::activity_rows::{ago, came, fate, fee, id, signer, to, told, what, when};
use super::activity_said::{
    chain_button, dropped, lead, read_back, ALONE, AMISS, FORGET, LIMIT, NONE,
};
use super::activity_shield;
use super::frame::begin;
use super::notice::notice;
use crate::wallet::accounts::sends_here;
use crate::wallet::history::Seen;
use crate::wallet::look::ink::{DIM, ROW_LINE, SOFT, SUB, TEXT};
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::{line, plain, px, right, text, width, wrapped};
use crate::wallet::look::shapes::{rule, Style};
use crate::wallet::screen::hits::{self, Press};
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::send::sent::Sent;
use crate::wallet::state::shield_log::Entry;
use crate::wallet::state::State;

/// One row: a transaction this wallet sent, one it read, or one the shield
/// service keeps.
#[derive(Clone, Copy)]
pub enum Row<'a> {
    Sent(&'a Sent),
    Seen(&'a Seen),
    Shield(&'a Entry),
}

/// The rows of the open side's accounts on this network, newest first.
pub fn listed(state: &State) -> Vec<Row<'_>> {
    let (chain, me) = (crate::wallet::chain::current().id, state.acct.address);
    let sent =
        state.broadcast.sent.list.iter().filter(|s| s.chain == chain && sends_here(state, &s.from));
    let seen = state.history.seen.iter().filter(|s| s.chain == chain && s.me == me);
    let shield = activity_shield::listed(state).into_iter().map(Row::Shield);
    let mut out: Vec<Row> = sent.map(Row::Sent).chain(seen.map(Row::Seen)).chain(shield).collect();
    /* One sent before the clock was set is of this session: the newest. */
    out.sort_by_key(|r| {
        core::cmp::Reverse(match r {
            Row::Sent(s) => (s.at_s.unwrap_or(u64::MAX), s.at_ms),
            Row::Seen(s) => (s.at_s, 0),
            Row::Shield(e) => (e.at_s, 0),
        })
    });
    out
}

pub fn activity(state: &State, fb: &mut PaintBuffer) {
    let c = begin(state, fb);
    plain(fb, c.x, c.y, Kind::Title, "Activity");
    let mut y = c.y + line(Kind::Title) + px(6);
    y += wrapped(fb, c.x, y, c.w, Kind::Sub, &lead(state), SUB) + px(20);
    if let Some(why) = state.failure {
        let end = notice(fb, c.x, y, c.w, "Forget the history", why);
        hits::put(Press::Dismiss, Rect::new(c.x, y, c.w, end - y));
        y = end + px(20);
    }
    if let Some(why) = state.history.amiss {
        y = notice(fb, c.x, y, c.w, ALONE, AMISS[why as usize]) + px(20);
    }
    if let Some(said) = read_back(state) {
        y += wrapped(fb, c.x, y, c.w, Kind::Hint, &said, DIM) + px(12);
    }
    let rows = listed(state);
    if rows.is_empty() {
        y += wrapped(fb, c.x, y, c.w, Kind::Body, NONE, SOFT) + px(8);
    }
    let now = (nonos_libc::mk_uptime_ms(), crate::wallet::clock::now_s());
    for r in &rows {
        let lines = match r {
            Row::Sent(s) => sent_lines(state, s, now),
            Row::Seen(s) => seen_lines(s, now.1),
            Row::Shield(e) => activity_shield::lines(e, now.1),
        };
        y = row(fb, c, y + px(11), &lines) + px(11);
        rule(fb, c.x, y, c.w, ROW_LINE);
    }
    y += px(14);
    let kept_there = activity_shield::said(state);
    for said in dropped(state).iter().chain(&kept_there).map(String::as_str).chain([LIMIT]) {
        y += wrapped(fb, c.x, y, c.w, Kind::Hint, said, DIM) + px(4);
    }
    let (read, how) = chain_button(state);
    let ours = rows.iter().any(|r| !matches!(r, Row::Shield(_)));
    let any = ours || state.history.amiss.is_some();
    let style = if any { Style::Plain } else { Style::Off };
    let buttons = match state.history.asked && any {
        true => {
            [("Keep it", Style::Plain, Press::Dismiss), (FORGET, Style::Final, Press::Footer(0))]
        }
        false => [(read, how, Press::Footer(1)), (FORGET, style, Press::Footer(0))],
    };
    actions(fb, c, &buttons, &[("Esc", "Back")]);
}

/* What and its fate, who and when, then the small lines under them. */
type Lines = ([(String, String); 2], Vec<String>);

fn sent_lines(state: &State, s: &Sent, (up, unix): (i64, u64)) -> Lines {
    let day = match s.at_s {
        Some(at) => when(at, unix),
        None => ago(up.saturating_sub(s.at_ms).max(0) as u64 / 1000),
    };
    let payout = activity_payout::payout(state, s);
    let (end, more) = payout.unwrap_or_else(|| (fate(s), None));
    let lead = [(what(&s.did), end), (to(&s.did.to), day)];
    let under = [more, Some(fee(&s.did)), signer(s).or_else(|| own(state, s)), Some(id(&s.hash))];
    (lead, under.into_iter().flatten().collect())
}

/* A row the Private side's own account sent names it. */
fn own(state: &State, s: &Sent) -> Option<String> {
    (s.from != state.acct.address)
        .then(|| format!("From {}, the Private side's own account", checksummed_text(&s.from)))
}

fn seen_lines(s: &Seen, unix: u64) -> Lines {
    let mut under = Vec::from([told(s, unix)]);
    if s.hash != [0; 32] {
        under.push(id(&s.hash));
    }
    let [first, second] = came(s);
    ([first, second], under)
}

/* A pair that does not fit one line is set on two; the y under the row. */
fn row(fb: &mut PaintBuffer, c: Rect, mut y: u32, (lead, under): &Lines) -> u32 {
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
    for words in under {
        y += wrapped(fb, c.x, y, c.w, Kind::Hint, words, DIM);
    }
    y
}
