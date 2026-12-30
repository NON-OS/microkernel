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
//! A wallet on its way and one nobody finished: their screens, and that no
//! press or key makes either usable before its words are confirmed. No
//! keyring and no disk answers here.

use nonos_app_skeleton::{KEY_ENTER, KEY_ESC};
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::state::{State, VIEW_RECEIVE, VIEW_SEND, VIEW_SETTINGS};

use crate::input::{click as press, key};
use crate::side_keys::presses;
use crate::side_states;

/// The pause event/custody/backup.rs keeps before a second press of the
/// backup confirm is taken.
const PAUSE_MS: i64 = 1_500;

/// Create was pressed and the keyring is looking.
pub fn making() -> State {
    let mut s = side_states::welcome();
    s.vault.restore_tried = true;
    press(&mut s, Press::Footer(0));
    s
}

/// Found at a restart.
pub fn unfinished() -> State {
    let mut s = side_states::welcome();
    (s.vault.restore_tried, s.vault.unfinished) = (true, true);
    (s.vault.saved, s.vault.marked, s.vault.wallet_id) = (true, true, 3);
    s
}

/// Its removal pressed once.
pub fn removing() -> State {
    let mut s = unfinished();
    press(&mut s, Press::Footer(1));
    s
}

/// The words, once said to be on paper.
pub fn words_again() -> State {
    let mut s = words();
    press(&mut s, Press::Footer(0));
    s
}

/// The words on screen, not confirmed yet.
pub fn words() -> State {
    let mut s = unfinished();
    s.custody.backup_count = 24;
    for (i, w) in s.custody.backup_words.iter_mut().enumerate() {
        *w = 80 * i as u16;
    }
    s.keys.backup_active = true;
    s
}

pub fn finish_presses() {
    let mut s = making();
    let ticket = s.vault.making.unwrap().ticket;
    assert_eq!(presses(&s), [Press::Footer(0)], "only Stop while the words are made");
    press(&mut s, Press::Footer(0));
    assert!(!s.vault.making.unwrap().running && s.failure.is_some());
    press(&mut s, Press::Footer(0));
    let on = s.vault.making.unwrap();
    assert!(on.running && on.ticket == ticket, "Create goes on with the same request");

    for view in [VIEW_SEND, VIEW_RECEIVE, VIEW_SETTINGS] {
        let mut s = unfinished();
        s.view = view;
        assert_eq!(presses(&s), [Press::Footer(0), Press::Footer(1)]);
        for code in [KEY_ESC, KEY_ENTER, u32::from(b'r')] {
            key(&mut s, code);
        }
        assert!(s.vault.unfinished && !s.acct.address_ready);
    }
    /* Removed only at the second press, and not when the disk refuses. */
    let mut s = removing();
    assert!(s.vault.unfinished && s.keys.armed);
    press(&mut s, Press::Footer(0));
    assert!(!s.keys.armed && !s.keys.backup_active && s.failure.is_none(), "Keep it");
    let mut s = removing();
    press(&mut s, Press::Footer(1));
    assert!(s.vault.unfinished && s.vault.wallet_id == 3 && s.failure.is_some());

    /* Confirmed, but the disk did not take the note: nothing is usable. */
    let mut s = words();
    key(&mut s, KEY_ENTER);
    assert!(s.keys.armed && s.custody.backup_count == 24, "one press never loses the words");
    /* A held Enter or a double click: the second press comes too soon. */
    key(&mut s, KEY_ENTER);
    assert!(s.keys.armed && s.custody.backup_count == 24, "an Enter too soon is not taken");
    press(&mut s, Press::Footer(0));
    assert!(s.keys.armed && s.custody.backup_count == 24, "a click too soon is not taken");
    nonos_libc::pass_ms(PAUSE_MS);
    key(&mut s, KEY_ENTER);
    assert!(s.keys.backup_active && s.vault.unfinished && !s.acct.address_ready);
    assert!(s.failure.is_some() && s.custody.backup_count == 24);
    /* Never kept on the disk: the confirmation alone finishes it. */
    s.vault.saved = false;
    key(&mut s, KEY_ENTER);
    nonos_libc::pass_ms(PAUSE_MS);
    press(&mut s, Press::Footer(0));
    assert!(!s.keys.backup_active && !s.vault.unfinished && s.acct.address_ready);
    assert_eq!((s.custody.backup_count, s.custody.backup_words[1]), (0, 0));
    /* The frames drawn after this one read the clock as it was. */
    nonos_libc::pass_ms(-2 * PAUSE_MS);
}
