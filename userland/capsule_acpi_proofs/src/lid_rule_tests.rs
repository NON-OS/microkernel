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
//! Naming the machine's audio when it cannot play.
//! The lids' rule: read every two seconds while there is a lid, open when
//! any lid reads open, and told to the kernel only when the state it reads
//! is one the kernel does not have.

use crate::lid_rule::{combined, due, next, tell, LID_POLL_MS};

#[test]
fn a_lid_is_read_every_two_seconds_and_no_lid_never() {
    assert_eq!(LID_POLL_MS, 2_000);
    assert_eq!(next(1_000), 3_000);
    assert_eq!(next(u64::MAX), u64::MAX, "the clock at its end");
    assert!(due(true, 3_000, 3_000) && !due(true, 2_999, 3_000));
    assert!(!due(false, 9_000, 0), "a machine without a lid");
}

#[test]
fn any_lid_open_is_open_and_an_unread_lid_counts_for_nothing() {
    assert_eq!(combined([Some(false), Some(true)]), Some(true));
    assert_eq!(combined([Some(true), Some(false)]), Some(true));
    assert_eq!(combined([Some(false), None, Some(false)]), Some(false));
    assert_eq!(combined([None, Some(true)]), Some(true));
    assert_eq!(combined([None, None]), None);
    assert_eq!(combined([]), None);
}

#[test]
fn the_kernel_is_told_only_a_state_it_does_not_have() {
    assert_eq!(tell(None, Some(false)), Some(false), "the first reading");
    assert_eq!(tell(Some(false), Some(true)), Some(true));
    assert_eq!(tell(Some(true), Some(true)), None);
    assert_eq!(tell(Some(true), None), None, "nothing read, nothing told");
}
