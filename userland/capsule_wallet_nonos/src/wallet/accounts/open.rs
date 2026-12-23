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

//! Opening an account and keeping the list across reboots.

use core::sync::atomic::{AtomicU8, Ordering};

use crate::wallet::state::State;

/* Accounts that asked the keyring for a signature since the list was read. */
static SIGNED: AtomicU8 = AtomicU8::new(0);

/* Open the account at `at` in the list: every screen reads it from now on.
 * False when the store would not keep it as the open one for the next boot. */
pub fn switch(state: &mut State, at: usize) -> bool {
    let Some(account) = state.acct.list.get(at).copied() else { return true };
    if at as u8 == state.acct.open && state.vault.wallet_id == account.id {
        return true;
    }
    /* Nothing of the last account's shield stays: its store, its history
     * and the spend it followed belong to that account. */
    crate::wallet::shield::open::forget_account(state);
    state.vault.wallet_id = account.id;
    state.acct.address = account.address;
    state.acct.open = at as u8;
    crate::wallet::state::forget_live(state);
    save(state)
}

/* Keep the list across reboots, beside the vault. False when the store
 * would not take it. A wallet in memory only has no list to keep, and the
 * one on the disk belongs to the wallet stored there. */
pub fn save(state: &State) -> bool {
    if !state.vault.saved {
        return true;
    }
    crate::wallet::vault::remember_accounts(&listed(state)).is_ok()
}

/* The mark of the history file set, and nothing else of the list changed:
 * accounts still owed to this window stay named on the disk. */
pub fn save_mark(state: &State, mark: u64) -> bool {
    let list = state.acct.owed.unwrap_or_else(|| listed(state));
    crate::wallet::vault::remember_accounts(&super::file::List { history: mark, ..list }).is_ok()
}

/* The list as the file keeps it: count, open, the path of each account
 * after the first, and the accounts that signed. */
pub fn listed(state: &State) -> crate::wallet::accounts::file::List {
    use crate::wallet::accounts::file::{List, BRANCH};
    let count = state.acct.list.len().clamp(1, 8) as u8;
    let mut paths = [0u8; 7];
    for (slot, a) in paths.iter_mut().zip(state.acct.list.iter().skip(1)) {
        *slot = a.index | if a.branched { BRANCH } else { 0 };
    }
    let shown = (state.acct.shown | SIGNED.load(Ordering::Relaxed)) & !(0xFFu16 << count) as u8;
    List { count, open: state.acct.open.min(count - 1), shown, paths, history: state.history.mark }
}

/* The open account asks the keyring for a signature: its public key will be
 * public, so it is marked and the list kept at once. */
pub fn signing(state: &State) {
    SIGNED.fetch_or(1 << state.acct.open.min(7), Ordering::Relaxed);
    let _ = save(state);
}

/* A new phrase or key: no account of the old one is marked. */
pub(super) fn forget_signed() {
    SIGNED.store(0, Ordering::Relaxed);
}

/* Whether the account at `place` has signed anything, kept or this session. */
pub fn signed(state: &State, place: u8) -> bool {
    (state.acct.shown | SIGNED.load(Ordering::Relaxed)) & (1 << place.min(7)) != 0
}
