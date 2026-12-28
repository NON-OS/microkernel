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

//! The header's place for where the chats are held: it shows only the
//! three words it knows, and nothing until the box says one.

use crate::model::home::word;
use crate::model::state::Model;

#[test]
fn only_the_three_known_words_are_shown() {
    for w in ["kept", "live", "locked"] {
        assert_eq!(word(w), Some(w));
    }
    for w in ["", "Kept", "kept ", "kept\u{202E}", "unlocked", "lockedx"] {
        assert_eq!(word(w), None, "{w:?}");
    }
}

#[test]
fn nothing_is_shown_until_the_box_says() {
    assert_eq!(word(&Model::new().home), None);
}
