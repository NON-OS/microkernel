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

//! What of the wallet is still under way, and what could not be looked at.
//! While anything here is under way the wallet is not removed: its history,
//! its nonces and the addresses it watches are what settles it.

use alloc::vec::Vec;

use crate::wallet::chain;
use crate::wallet::order::intake::{Pending, Step};
use crate::wallet::screen::settings::words::{offered, METER};
use crate::wallet::state::State;

pub const SENDING: &str = "A payment is on its way, or is not known to have settled.";
pub const WORKING: &str = "Work of this wallet is under way.";
pub const ORDER: &str = "An order is open.";
pub const DISPUTE: &str = "An order is in dispute.";
pub const REFUND: &str = "Money waits at an address a refund goes to, or is due there.";
pub const BUDGET: &str = "The meter is running: it has a budget it may still spend.";
pub const CHANNEL: &str = "A payment channel of the meter still holds NOX.";
pub const NOTES: &str = "The private pool holds notes of this wallet that are not spent.";
pub const SPEND: &str = "A private payment has not landed.";
pub const PAYOUT: &str = "The pool keeps a payout for an account of this wallet. Claim it first.";

pub const NO_METER: &str = "The meter did not answer, so its budget and channels are not known.";
pub const NO_POOL: &str = "The private pool was not read, so notes in it are not known.";
pub const NO_OWED: &str = "The private pool did not say whether it keeps a payout of this wallet.";
pub const OTHERS: &str = "The pool keeps a payout for an account this wallet paid. Anyone can \
    claim it for that account, but nothing here will list it any more.";
pub const NO_HISTORY: &str =
    "The history of this wallet could not be read, so a payment on its way is not known.";
pub const NO_LIST: &str = "Not every account of this wallet is back from the disk.";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Standing {
    /// Each refuses the removal.
    pub open: Vec<&'static str>,
    /// Each must be accepted.
    pub unread: Vec<&'static str>,
}

/// How the wallet stands at `now_s`, from what was last read.
pub fn standing(state: &State, now_s: u64) -> Standing {
    let mut s = Standing::default();
    let sent = &state.broadcast.sent.list;
    s.open.extend(sent.iter().any(|x| x.fate.open()).then_some(SENDING));
    let ui = &state.shield_ui;
    let working = state.action.is_some()
        || state.publisher.sending.is_some()
        || ui.waiting.is_some()
        || ui.confirming.is_some()
        || state.backup.busy();
    s.open.extend(working.then_some(WORKING));
    s.open.extend(state.meter.purchase.as_deref().and_then(order));
    let landed = &state.meter.landed;
    let found = landed.scan.found.iter().any(|f| f.2.any());
    let waits = !landed.due.entries.is_empty() || found || landed.moving.is_some();
    s.open.extend(waits.then_some(REFUND));
    meter(state, now_s, &mut s);
    pool(state, &mut s);
    let history = state.history.owed || state.history.amiss.is_some();
    s.unread.extend((state.vault.saved && (history || !state.history.open)).then_some(NO_HISTORY));
    s.unread.extend(state.acct.owed.is_some().then_some(NO_LIST));
    s
}

/// An order from the press that made it until its money is where it stays.
fn order(p: &Pending) -> Option<&'static str> {
    match &p.step {
        Step::Consent | Step::Failed(_) | Step::Opened(_) | Step::Kept(_) | Step::Bought(_) => None,
        Step::Fund(_) => match &p.watch.status {
            Some(s) if s.state == 3 => Some(DISPUTE),
            /* Released or refunded, and nothing over at its address. */
            Some(s) if matches!(s.state, 4 | 5) && s.pending == 0 && s.extra == 0 => None,
            _ => Some(ORDER),
        },
        _ => Some(ORDER),
    }
}

fn meter(state: &State, now_s: u64, s: &mut Standing) {
    let Some(a) = &state.meter.account else {
        /* Where nothing takes what a meter pays, none can be running. */
        return s.unread.extend(offered(METER).then_some(NO_METER));
    };
    let runs = (a.left > 0 && a.expiry > now_s) || state.meter.job.is_some();
    s.open.extend(runs.then_some(BUDGET));
    /* A closed channel holds nothing past what it paid. */
    s.open.extend(a.rows.iter().any(|r| r.deposit > r.settled).then_some(CHANNEL));
    s.unread.extend((usize::from(a.total) > a.rows.len()).then_some(NO_METER));
}

fn pool(state: &State, s: &mut Standing) {
    let ui = &state.shield_ui;
    let read = ui.pool.as_ref().filter(|p| p.read_to.is_some());
    let holds = |text: &str| text.bytes().any(|b| (b'1'..=b'9').contains(&b));
    let notes = read.is_some_and(|p| p.held.iter().any(|h| h.spendable > 0 || h.pending > 0))
        || ui.held.iter().flatten().any(|h| holds(&h.spendable) || holds(&h.pending));
    s.open.extend(notes.then_some(NOTES));
    let flying = ui.spend.as_ref().is_some_and(|x| x.tx.is_none()) || !ui.earlier.is_empty();
    s.open.extend(flying.then_some(SPEND));
    /* A wallet from a key has no account in the pool. */
    let has = state.acct.words != crate::wallet::state::WORDS_NONE;
    let net = chain::current();
    let unread = (net.pool.is_some() && read.is_none())
        || (net.shield && ui.held.iter().any(Option::is_none));
    s.unread.extend((has && unread).then_some(NO_POOL));
    if has && net.pool.is_some() {
        owed(state, s);
    }
}

/// A payout of the wallet's own account has only to be claimed; one of an
/// account it paid may never be taken there, so it does not refuse for good.
fn owed(state: &State, s: &mut Standing) {
    let own = |to: &[u8; 20]| {
        let mut all = state.acct.list.iter().chain(&state.acct.settle);
        *to == state.acct.address || all.any(|a| a.address == *to)
    };
    let Some(o) = &state.shield_ui.owed.read else { return s.unread.push(NO_OWED) };
    s.open.extend(o.list.iter().any(|k| own(&k.to)).then_some(PAYOUT));
    s.unread.extend(o.list.iter().any(|k| !own(&k.to)).then_some(OTHERS));
    s.unread.extend((o.more > 0).then_some(NO_OWED));
}
