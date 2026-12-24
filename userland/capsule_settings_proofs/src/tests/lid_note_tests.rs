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

//! What Settings says of the lid is what the shell does with it: the
//! screen goes dark and nothing else stops, and it locks only with a
//! passphrase set and the Security switch on.

use crate::field_note_user::note;
use crate::settings::state::power::NOTE;
use nonos_policy_proto::Field;

const SHELL: &str = include_str!("../../../capsule_desktop_shell/src/state/lid.rs");

#[test]
fn the_lid_words_match_what_the_shell_does() {
    // Closing the lid has one outcome in the shell: a dark screen.
    let on_close = &SHELL[SHELL.find("pub enum OnClose").expect("the choices")..];
    let on_close = &on_close[..on_close.find('}').expect("its end")];
    assert_eq!(on_close.matches(',').count(), 1, "a new lid choice: change the words");
    assert!(on_close.contains("Blank"));
    assert!(SHELL.contains("lock_on_lid && offered"), "the lock needs a passphrase");
    for said in ["only turns the screen off", "keeps running", "lock passphrase is set"] {
        assert!(NOTE.contains(said), "{said}");
    }
    let row = note(Field::LockOnLid).expect("the lid switch says what it needs");
    assert!(row.contains("passphrase") && row.contains("keeps running"), "{row}");
    for words in [NOTE, row] {
        assert!(
            !["sleep mode", "suspend", "hibernate"].iter().any(|w| words.contains(w)),
            "{words}"
        );
    }
}
