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

//! Reading token payments back from the chain, a batch at a time, started
//! and stopped by the person: up to today first, then further back. Each
//! batch that came is kept at once, so stopping loses nothing.

use super::chain::{next, read_too, request, Stretch, Who, PAGE_LEAST, PAGE_MOST};
use super::file::{Span, SPANS_MAX};
use super::seen::{Seen, SEEN_MAX};
use crate::wallet::net::step::Job;
use crate::wallet::send::{ASSET_NOX, ASSET_USDC};
use crate::wallet::state::State;

/// Blocks read back at one press: some four and a half months.
const PRESS: u64 = 1_000_000;

pub const REFUSED: &str = "The node did not list token payments, so they could not be checked. \
    What was read before stays. Try again, or later.";
pub const FULL: &str = "The list is full: older payments would push out newer ones, so the \
    reading stopped.";

/// A reading under way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reading {
    pub chain: u64,
    pub me: [u8; 20],
    /// Blocks to one request now, fewer once a node refused more.
    pub page: u64,
    /// Older blocks still to read for this press.
    pub left: u64,
}

fn who(state: &State) -> Who {
    let c = crate::wallet::chain::current();
    let coins = [(ASSET_NOX, c.nox), (ASSET_USDC, c.usdc)];
    Who { chain: c.id, me: state.acct.address, coins }
}

/// The blocks read for the open account on this network.
pub fn span(state: &State) -> Option<&Span> {
    let (chain, me) = (crate::wallet::chain::current().id, state.acct.address);
    state.history.spans.iter().find(|s| s.chain == chain && s.me == me)
}

/// Whether a reading of the open account is under way.
pub fn on(state: &State) -> bool {
    let w = crate::wallet::chain::current().id;
    state.history.reading.is_some_and(|r| r.chain == w && r.me == state.acct.address)
}

pub fn start(state: &mut State) {
    let (chain, me) = (crate::wallet::chain::current().id, state.acct.address);
    state.history.reading = Some(Reading { chain, me, page: PAGE_MOST, left: PRESS });
    state.history.said = None;
}

fn stop(state: &mut State, why: Option<&'static str>) {
    state.history.reading = None;
    state.history.said = why;
}

fn head(state: &State) -> Option<u64> {
    let at = usize::from(crate::wallet::chain::picked());
    state.net.last_read.get(at).copied().flatten().map(|r| r.block)
}

/// The next batch, or None when none is due or no block was read yet.
pub fn job(state: &mut State) -> Option<Job> {
    if !on(state) {
        state.history.reading = None;
        return None;
    }
    let r = state.history.reading?;
    let s = next(span(state), head(state)?, r.page).filter(|s| !s.older || r.left > 0);
    let Some(s) = s else {
        stop(state, None);
        return None;
    };
    let who = who(state);
    Some(Job::logs(request(&who, &s, r.page), who, s, r.page))
}

/// A batch's rows, or None when it did not come whole: asked again for
/// fewer blocks, until a node that takes even the fewest refuses.
pub fn took(state: &mut State, who: &Who, s: &Stretch, page: u64, rows: Option<&[Seen]>) {
    let Some(mut r) = state.history.reading.filter(|r| r.chain == who.chain && r.me == who.me)
    else {
        return;
    };
    let Some(rows) = rows else {
        r.page = page / 2;
        state.history.reading = Some(r);
        if r.page < PAGE_LEAST {
            stop(state, Some(REFUSED));
        }
        return;
    };
    /* What this wallet sent itself is listed already, with its fee. */
    let sent = &state.broadcast.sent.list;
    let new = rows.iter().filter(|r| !sent.iter().any(|x| x.hash == r.hash)).copied();
    let new: alloc::vec::Vec<Seen> = new.collect();
    let h = &mut state.history;
    if s.older && h.seen.len() + new.len() > SEEN_MAX {
        return stop(state, Some(FULL));
    }
    h.dropped = h.dropped.saturating_add(super::seen::merge(&mut h.seen, &new));
    let mine = |x: &Span| x.chain == who.chain && x.me == who.me;
    let read = read_too(h.spans.iter().find(|x| mine(x)), s, who.chain, who.me);
    h.spans.retain(|x| !mine(x));
    if h.spans.len() == SPANS_MAX {
        h.spans.remove(0);
    }
    h.spans.push(read);
    if s.older {
        r.left = r.left.saturating_sub(s.to - s.from + 1);
    }
    h.reading = Some(r);
    super::keep(state);
}
