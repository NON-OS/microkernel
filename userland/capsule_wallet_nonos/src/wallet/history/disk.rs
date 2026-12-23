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

//! The history between the window and this computer's disk.

use alloc::vec::Vec;

use nonos_libc::{mk_uptime_ms, random_fill};
use nonos_seal::NONCE_LEN;

use super::book::{forget as forgotten, put, take, Shelf, Wrote};
use super::file::{body, Rows, FILE_LEN};
use super::held::{Held, Kept};
use crate::wallet::clock::now_s;
use crate::wallet::ipc::{history_key, wipe};
use crate::wallet::state::State;
use crate::wallet::vault::{load_whole, persistent, save_history, HISTORY_PATH};

struct Disk<'a> {
    state: &'a State,
}

impl Shelf for Disk<'_> {
    fn keeps(&self) -> bool {
        persistent()
    }

    fn read(&mut self) -> Option<Vec<u8>> {
        load_whole(HISTORY_PATH, FILE_LEN)
    }

    fn write(&mut self, file: &[u8]) -> bool {
        save_history(file).is_ok()
    }

    fn mark(&mut self, mark: u64) -> bool {
        crate::wallet::accounts::save_mark(self.state, mark)
    }

    fn nonce(&mut self) -> Option<[u8; NONCE_LEN]> {
        let mut n = [0u8; NONCE_LEN];
        (random_fill(&mut n) == NONCE_LEN as i64).then_some(n)
    }
}

/* The key of this wallet's history, wiped once `f` is done with it. */
fn keyed<T>(state: &State, f: impl FnOnce(&[u8; 32], &[u8; 20]) -> T) -> Option<T> {
    let me = state.acct.list.first()?.address;
    let root = crate::wallet::accounts::root_id(state);
    let mut key = history_key(state.vault.keyring_port, state.vault.owner_pid, root).ok()?;
    let out = f(&key, &me);
    wipe(&mut key);
    Some(out)
}

/// Read the history back, once: rows sent in this session stay in front.
/// False when the disk or the keyring did not answer. A wallet that is in
/// memory only has none, and the one on the disk is another wallet's.
pub fn open(state: &mut State) -> bool {
    if state.history.open || !state.vault.saved {
        return true;
    }
    let (mark, now) = (state.history.mark, mk_uptime_ms());
    let read = keyed(state, |key, me| take(&mut Disk { state }, key, me, mark, now)).flatten();
    let Some((mark, rows)) = read else {
        state.history.owed = true;
        return false;
    };
    state.history.open = true;
    state.history.mark = mark;
    state.history.kept = if persistent() { Kept::Disk } else { Kept::Nothing };
    match rows {
        Ok(rows) => adopt(state, rows, now),
        Err(why) => state.history.amiss = Some(why),
    }
    true
}

fn adopt(state: &mut State, rows: Rows, now_ms: i64) {
    let h = &mut state.history;
    h.since = h.since.max(rows.since);
    h.dropped = h.dropped.saturating_add(rows.dropped);
    h.dropped = h.dropped.saturating_add(super::seen::merge(&mut h.seen, &rows.seen));
    for span in rows.spans {
        if !h.spans.iter().any(|s| (s.chain, s.me) == (span.chain, span.me)) {
            h.spans.push(span);
        }
    }
    let unix = now_s();
    state.broadcast.sent.restore(rows.sent, now_ms, unix);
}

/* What is written: this wallet's own rows, and no one else's. */
fn rows(state: &State) -> Rows {
    let (ledger, h) = (&state.broadcast.sent, &state.history);
    let mine = ledger.list.iter().filter(|s| !h.others.contains(&s.hash));
    Rows {
        sent: mine.map(|s| (*s, ledger.publisher.contains(&s.hash))).collect(),
        seen: h.seen.clone(),
        spans: h.spans.clone(),
        dropped: h.dropped.saturating_add(ledger.dropped),
        since: h.since,
    }
}

/// Write the history when it changed. Called after each send and each
/// reading; quiet on a boot that keeps nothing and for a wallet in memory.
/// False when it should be on the disk and is not.
pub fn keep(state: &mut State) -> bool {
    if !state.vault.saved {
        return true;
    }
    if !open(state) {
        return false;
    }
    let rows = rows(state);
    let same = body(&rows, 0);
    let none = rows.sent.is_empty() && rows.seen.is_empty() && rows.spans.is_empty();
    if same == state.history.last || (none && state.history.last.is_empty()) {
        state.history.owed = false;
        return true;
    }
    let mut mark = state.history.mark;
    let wrote = keyed(state, |key, me| put(&mut Disk { state }, key, me, &mut mark, &rows));
    let h = &mut state.history;
    h.mark = mark;
    (h.kept, h.owed) = match wrote {
        Some(Wrote::Done) => (Kept::Disk, false),
        Some(Wrote::Nothing) => (Kept::Nothing, false),
        Some(Wrote::Failed) | None => (Kept::Failed, true),
    };
    if !h.owed {
        h.last = same;
    }
    !state.history.owed
}

/// Forget the history, on the disk and here. A payment still on its way is
/// kept until it settles, since the next one's nonce hangs on it. False when
/// the disk did not take it, and nothing was forgotten.
pub fn forget(state: &mut State) -> bool {
    let (mut mark, since) = (state.history.mark, now_s());
    if state.vault.saved && !forgotten(&mut Disk { state }, &mut mark, since) {
        return false;
    }
    let others = core::mem::take(&mut state.history.others);
    state.history = Held { mark, since, open: true, others, ..Held::default() };
    let ledger = &mut state.broadcast.sent;
    ledger.list.retain(|s| s.fate.open());
    ledger.dropped = 0;
    true
}

/// Another wallet takes the window: nothing of the last one's history goes
/// under this one's name. The mark on the disk stands until `open` has seen
/// whether the file there is this wallet's.
pub fn renew(state: &mut State) {
    let me = state.acct.address;
    let mark = crate::wallet::vault::recall_accounts().map_or(0, |l| l.history);
    let others = state.broadcast.sent.list.iter().filter(|s| s.from != me).map(|s| s.hash);
    state.history = Held { mark, others: others.collect(), ..Held::default() };
}

/// The new wallet is on the disk: the history there is read when it is this
/// wallet's, and wiped when it is the last one's.
pub fn begin(state: &mut State) {
    if !open(state) || state.history.amiss != Some(super::book::Amiss::Broken) {
        return;
    }
    let mut mark = state.history.mark;
    if forgotten(&mut Disk { state }, &mut mark, 0) {
        (state.history.mark, state.history.amiss) = (mark, None);
    }
}

/// Take the shield's list of what arrived in the pool for the open account.
pub fn arrived(state: &mut State, body: &str) {
    use crate::wallet::send::{ASSET_ETH, ASSET_NOX, ASSET_USDC};
    let (chain, me) = (crate::wallet::chain::current().id, state.acct.address);
    let coin = |a: &[u8; 20]| {
        let all = [ASSET_ETH, ASSET_NOX, ASSET_USDC];
        all.into_iter().find(|c| crate::wallet::shield::pool_call::contract(*c) == *a)
    };
    let Some(mut got) = super::pool::arrived(body, chain, me, now_s(), coin) else { return };
    let h = &mut state.history;
    got.rows.retain(|r| r.at_s == 0 || r.at_s > h.since);
    h.unlisted = got.older;
    h.dropped = h.dropped.saturating_add(super::seen::merge(&mut h.seen, &got.rows));
    keep(state);
}
