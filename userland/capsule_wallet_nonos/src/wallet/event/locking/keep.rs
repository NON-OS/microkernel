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

//! The one place a new wallet is written down.
//!
//! Called from generate, import and recover so the three paths cannot drift
//! apart, and so the status line says the same thing about a machine that
//! cannot keep a wallet no matter how the wallet arrived.

use super::keep_disk::Disk;
use super::keep_plan::{keep_records, kept_status, Came, Kept};
use crate::wallet::state::{State, WORDS_HELD, WORDS_NONE};

/// Seal the wallet to this machine and store it, then say which happened.
///
/// A failure here is not a failed wallet. The keys are in the keyring and the
/// session works; what is lost is the next boot, and the words on the backup
/// screen are still the way back. Saying so plainly is better than a silent
/// success the user only discovers is false after a reboot. The records are
/// written in the order `keep_plan` sets, each one checked.
/// A wallet from a private key has no words. One nobody confirmed the words
/// of is written down as that, and its shield stays closed.
pub fn keep(state: &mut State, came: Came) {
    let from_key = came == Came::Key;
    /* A new wallet in place of another: nothing of the last one stays on
     * screen, as when another account is opened. */
    crate::wallet::state::forget_live(state);
    crate::wallet::shield::open::forget_account(state);
    crate::wallet::accounts::reset_root(state);
    crate::wallet::history::renew(state);
    state.acct.words = if from_key { WORDS_NONE } else { WORDS_HELD };
    /* A boot that keeps nothing writes nothing: a cleared vault would still
     * reach the stick there, and the new one never would. */
    let kept = if crate::wallet::vault::persistent() {
        keep_records(&mut Disk { state }, came)
    } else {
        Kept::Live
    };
    settle(state, came, kept);
    crate::wallet::history::begin(state);
}

const BESIDE: &str =
    "Another wallet is stored on this computer and was left as it is, so this one \
     is gone at reboot. Keep its backup file and password.";

/// Take up a wallet from words beside one that is stored here and stays:
/// nothing is written, and this one lives until the computer is off.
pub fn keep_beside(state: &mut State) {
    crate::wallet::state::forget_live(state);
    crate::wallet::shield::open::forget_account(state);
    crate::wallet::accounts::reset_root(state);
    crate::wallet::history::renew(state);
    state.acct.words = WORDS_HELD;
    (state.vault.saved, state.vault.marked) = (false, false);
    state.vault.kept_note = Some(BESIDE);
    crate::wallet::shield::open::ensure(state);
}

fn settle(state: &mut State, came: Came, kept: Kept) {
    let from_key = came == Came::Key;
    state.vault.saved = kept == Kept::Landed;
    /* The mark may be on the disk even when a later record failed. */
    state.vault.marked = matches!(kept, Kept::Landed | Kept::Lost(_));
    /* Only a vault that could not be cleared is still on the disk, and it
     * is the last wallet's, which this boot does not hold. */
    state.vault.present = matches!(kept, Kept::LastStays(_));
    state.vault.kept_note = kept_status(kept, from_key).and_then(|s| core::str::from_utf8(s).ok());
    if let Some(status) = kept_status(kept, from_key) {
        state.status = status;
    }
    if came != Came::Unfinished {
        crate::wallet::shield::open::ensure(state);
    }
}
