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

//! Who may read a process's file root (rules_admit.rs).

use super::rules::may_read_root;

#[test]
fn a_root_is_read_by_the_process_itself_or_the_file_service_alone() {
    let vfs = Some(7);
    assert!(may_read_root(42, 42, vfs), "its own");
    assert!(may_read_root(7, 42, vfs), "the file service, which enforces it");
    assert!(!may_read_root(9, 42, vfs), "a sibling never learns where another is held");
    assert!(!may_read_root(9, 42, None), "no file service running: only its own");
    assert!(may_read_root(42, 42, None));
    assert!(!may_read_root(0, 0, Some(0)), "never pid 0");
}
