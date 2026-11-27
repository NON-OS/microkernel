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

//! What a rooted caller may not do, and who may set a root (rules_admit.rs).

use super::rules::{may_set_root, op_allowed};

#[test]
fn a_rooted_caller_may_not_walk_the_whole_store() {
    assert!(op_allowed(false, true));
    assert!(op_allowed(false, false));
    assert!(op_allowed(true, false));
    assert!(!op_allowed(true, true));
}

#[test]
fn only_the_process_or_its_parent_sets_its_root() {
    assert!(may_set_root(7, 7, Some(3)));
    assert!(may_set_root(3, 7, Some(3)));
    assert!(!may_set_root(4, 7, Some(3)));
    assert!(!may_set_root(4, 7, None));
    assert!(!may_set_root(0, 0, Some(0)));
    assert!(!may_set_root(0, 7, Some(0)));
}
