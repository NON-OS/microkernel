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
//! A wallet whose words nobody confirmed. It has no usable account and no
//! address on screen, and a restart offers to finish it or remove it.
//!
//! The record on the disk says unfinished until the words are confirmed, and
//! it is cleared before the address is ever drawn. So a wallet that carries
//! the mark has never shown an address to be paid at, and only such a one
//! is offered for removal.

use nonos_app_skeleton::EventOutcome;

use super::super::locking::keep_plan::Came;
use crate::wallet::accounts;
use crate::wallet::ipc::{forget_key, word_indices};
use crate::wallet::state::{State, VIEW_HOME, WORDS_UNREAD};
use crate::wallet::vault::{forget_vault, forget_words, remember_kind};

const NOT_NOTED: &str = "This machine's disk did not take the note that you wrote the words \
     down, so nothing was changed. Press again to try once more.";
const NO_WORDS: &str = "The words could not be read from this machine just now. Nothing was \
     changed: try again in a moment.";
const SURE: &str = "Its keys and words are taken off this computer. It never showed an address, \
     so nobody was asked to pay it. If you wrote the words down they still open it. Press \
     Remove it again to go on.";
const STILL_HERE: &str = "This machine's disk did not take the change, so the wallet is still \
     here. Try again in a moment.";

/// The keyring made `id`: written down as unfinished, then its words shown.
pub(super) fn made(state: &mut State, id: u32, address: [u8; 20]) {
    state.vault.making = None;
    state.vault.wallet_id = id;
    state.vault.lonewolf = Some(true);
    state.vault.unfinished = true;
    state.acct.address = address;
    state.failure = None;
    super::super::locking::keep::keep(state, Came::Unfinished);
    if state.vault.kept_note.is_none() {
        state.status = b"wallet made, write down the words";
    }
    state.keys.armed = false;
    state.keys.backup_active = true;
}

/// A restart found one: nothing of it is used until the person says.
pub fn found(state: &mut State) {
    state.vault.unfinished = true;
    state.vault.marked = true;
    state.status = b"";
    accounts::reset_root(state);
}

/// Show the words again.
pub fn finish(state: &mut State) -> EventOutcome {
    state.keys.armed = false;
    state.failure = None;
    if !read_words(state) {
        /* The keyring holds them only once they are opened from the disk. */
        accounts::words(state);
        if !read_words(state) {
            super::backup::wipe_backup(state);
            state.failure = Some(NO_WORDS);
            return EventOutcome::Repaint;
        }
    }
    state.scroll = 0;
    state.keys.backup_active = true;
    EventOutcome::Repaint
}

fn read_words(state: &mut State) -> bool {
    let (port, owner, id) =
        (state.vault.keyring_port, state.vault.owner_pid, state.vault.wallet_id);
    let read = word_indices(port, owner, id, &mut state.custody.backup_words);
    state.custody.backup_count = read.unwrap_or(0);
    read.is_ok()
}

/// The words are confirmed. The mark on the disk goes first: while a wallet
/// that was kept still carries it, nothing changes and false says so.
pub(super) fn finished(state: &mut State) -> bool {
    if !state.vault.unfinished {
        return true;
    }
    if state.vault.marked && remember_kind(Came::Words).is_err() && state.vault.saved {
        state.failure = Some(NOT_NOTED);
        return false;
    }
    state.vault.unfinished = false;
    state.vault.marked = false;
    state.acct.address_ready = true;
    state.view = VIEW_HOME;
    state.scroll = 0;
    crate::wallet::shield::open::ensure(state);
    let _ = super::super::probe::probe_tick::probe_kick(state);
    true
}

/// Remove it, at the second press. The vault goes first: without it a boot
/// restores nothing, whatever becomes of the rest.
pub fn remove(state: &mut State) -> EventOutcome {
    if !state.keys.armed {
        state.keys.armed = true;
        state.failure = Some(SURE);
        return EventOutcome::Repaint;
    }
    state.keys.armed = false;
    if forget_vault().is_err() {
        state.failure = Some(STILL_HERE);
        return EventOutcome::Repaint;
    }
    let words = forget_words().is_ok();
    let key = forget_key(state.vault.keyring_port, state.vault.owner_pid, state.vault.wallet_id);
    super::backup::wipe_backup(state);
    let vault = &mut state.vault;
    (vault.wallet_id, vault.lonewolf, vault.kept_note) = (0, None, None);
    (vault.unfinished, vault.marked, vault.saved) = (false, false, false);
    state.acct.address = [0; 20];
    state.acct.words = WORDS_UNREAD;
    state.acct.list.clear();
    state.failure = None;
    state.view = VIEW_HOME;
    state.status = match (words, key.is_ok()) {
        (true, true) => b"the unfinished wallet is removed",
        _ => b"the unfinished wallet no longer opens here; its sealed words go when the next wallet is made",
    };
    EventOutcome::Repaint
}
