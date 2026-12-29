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

//! The mark that asks setup to put the "Installed software" question again:
//! the one byte asks, a cleared mark and anything else ask nothing, and the
//! cleared mark is as long as the mark, as the store overwrites a record only
//! with one of the same length.

use nonos_policy_proto::setup_record::ASK_SOFTWARE_PATH;
use nonos_policy_proto::setup_record::{asks_software, ASK_CLEARED, ASK_DIR, ASK_MARK};

#[test]
fn only_the_mark_asks() {
    assert!(asks_software(&ASK_MARK));
    assert!(!asks_software(&ASK_CLEARED), "cleared once setup took it");
    for other in [&[][..], &[2], &[1, 0], &[1, 1], &[0xff]] {
        assert!(!asks_software(other), "{other:?}");
    }
}

#[test]
fn the_cleared_mark_overwrites_the_mark_in_place() {
    assert_eq!(ASK_MARK.len(), ASK_CLEARED.len());
    assert_ne!(ASK_MARK, ASK_CLEARED);
}

#[test]
fn the_mark_lives_in_its_own_tree() {
    assert!(ASK_SOFTWARE_PATH.starts_with(ASK_DIR));
    assert_eq!(ASK_SOFTWARE_PATH[ASK_DIR.len()], b'/');
}
