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

//! The hold came to its end: looked at once more, then removed, and the
//! window is as one that never held a wallet.

use nonos_backup::disk::{Disk, PART};

use super::unsettled::standing;
use super::wipe::{wipe, Left, Places};
use crate::wallet::accounts::{self, file::List};
use crate::wallet::clock::now_s;
use crate::wallet::ipc::forget_key;
use crate::wallet::state::{new_state, State};
use crate::wallet::vault::{self, backup_disk::Vfs};

pub const OPEN: &str = "Something of this wallet is not settled, so nothing was removed.";
pub const AGAIN: &str = "Not everything could be checked: it is listed below. Removing the wallet \
     loses track of it. Hold again to remove it all the same.";
pub const STAYED: &str = "This computer's disk did not take the change, so the wallet is still \
     here and nothing was removed. Try again in a moment.";

struct Here<'a> {
    state: &'a mut State,
}

impl Places for Here<'_> {
    fn vault(&mut self) -> bool {
        vault::forget_vault().is_ok()
    }

    fn words(&mut self) -> bool {
        vault::forget_words().is_ok()
    }

    fn history(&mut self) -> bool {
        crate::wallet::history::forget(self.state)
    }

    fn staging(&mut self) -> bool {
        let Some(part) = Vfs.read(PART) else { return true };
        Vfs.write(PART, &alloc::vec![0u8; part.len()]) && Vfs.keep(PART)
    }

    /* The mark stays, so an old copy of the history is still known as one. */
    fn accounts(&mut self) -> bool {
        let history = self.state.history.mark;
        let none = List { count: 1, open: 0, shown: 0, paths: [0; 7], history };
        vault::remember_accounts(&none).is_ok()
    }

    fn key(&mut self, id: u32) -> bool {
        forget_key(self.state.vault.keyring_port, self.state.vault.owner_pid, id).is_ok()
    }
}

/// Remove the wallet, or say why not.
pub fn act(state: &mut State) {
    if !allowed(state) {
        return;
    }
    accounts::ensure_root(state);
    /* The pool account and the store close before their keys go. */
    crate::wallet::shield::open::forget_account(state);
    let own = state.acct.list.iter().chain(&state.acct.settle);
    let ids: alloc::vec::Vec<u32> = own.map(|a| a.id).collect();
    /* A wallet in memory only may stand beside another one on the disk. */
    let on_disk = state.vault.saved || state.vault.marked;
    match wipe(&mut Here { state }, &ids, on_disk) {
        Some(left) => gone(state, &left),
        None => {
            crate::wallet::shield::open::ensure(state);
            state.remove.said = Some(STAYED);
        }
    }
}

/// Whether the hold may remove it now; false once it said why not.
pub fn allowed(state: &mut State) -> bool {
    let now = standing(state, now_s());
    let r = &mut state.remove;
    if !r.proved || !now.open.is_empty() {
        r.said = Some(OPEN);
        return false;
    }
    if !now.unread.is_empty() && r.accepted.as_ref() != Some(&now.unread) {
        (r.accepted, r.said) = (Some(now.unread), Some(AGAIN));
        return false;
    }
    true
}

/// The window without the wallet: made anew, so nothing read, typed or
/// signed for the last one can stay behind in it.
pub fn gone(state: &mut State, left: &Left) {
    state.backup.wipe();
    let mut new = new_state();
    accounts::forget_signed();
    let (old, v) = (&mut state.vault, &mut new.vault);
    (v.keyring_port, v.owner_pid) = (old.keyring_port, old.owner_pid);
    /* The disk was read: what may still be stored there is another's. */
    (v.restore_tried, v.present) = (true, old.present);
    core::mem::swap(&mut new.frame, &mut state.frame);
    core::mem::swap(&mut new.net.rails, &mut state.net.rails);
    (new.net.rail_count, new.net.link.route) = (state.net.rail_count, state.net.link.route);
    (new.shield, new.side) = (state.shield, state.side);
    new.status = match (left.disk, left.keys) {
        (false, false) => b"the wallet is removed from this computer",
        (true, _) => b"the wallet is removed; the disk kept some of its sealed records, which nothing here opens",
        (false, true) => b"the wallet is removed; its key leaves the keyring's memory when the computer is off",
    };
    *state = new;
}
