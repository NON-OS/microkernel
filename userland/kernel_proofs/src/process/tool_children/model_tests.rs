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

//! The children of a tool end with it (adr/0006-clang-lld-image-bound-tool-children.md):
//! the order the teardown keeps holds whenever a pid is used again; a late
//! list and an end by pid do not. The kernel text that keeps the order is
//! pinned in `glue_tests.rs`.

use super::model::{holds, run, Step};

const KEPT: [Step; 4] = [Step::Zombie, Step::List, Step::End, Step::Finalize];

#[test]
fn the_kept_order_ends_each_child_and_no_other_whenever_a_pid_is_used_again() {
    for other_at in 0..=KEPT.len() {
        assert!(holds(&run(&KEPT, false, other_at)), "pid used again before step {other_at}");
    }
}

#[test]
fn a_list_taken_after_the_finalize_leaves_a_child_to_pid_1() {
    let late = [Step::Zombie, Step::Finalize, Step::List, Step::End];
    assert!(!holds(&run(&late, false, late.len())));
}

#[test]
fn ending_by_pid_ends_the_stranger_that_took_the_pid() {
    let caught = (0..=KEPT.len()).any(|other_at| !holds(&run(&KEPT, true, other_at)));
    assert!(caught);
}
