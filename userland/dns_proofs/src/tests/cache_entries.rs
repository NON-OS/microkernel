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

//! What the answer cache holds for a name: one answer, the newest, found
//! whatever the case the name is asked in, as DNS names compare.

use crate::dns::Cache;

const NOW: u64 = 1_000;

#[test]
fn a_newer_answer_replaces_the_one_held() {
    let mut c = Cache::new();
    c.insert("example.com", [192, 0, 2, 1], 60_000, NOW);
    c.insert("example.com", [192, 0, 2, 2], 60_000, NOW);
    assert_eq!(c.lookup("example.com", NOW), Some([192, 0, 2, 2]));
}

#[test]
fn a_name_is_found_whatever_its_case() {
    let mut c = Cache::new();
    c.insert("Example.COM", [192, 0, 2, 1], 60_000, NOW);
    assert_eq!(c.lookup("example.com", NOW), Some([192, 0, 2, 1]));
    c.insert("EXAMPLE.com", [192, 0, 2, 2], 60_000, NOW);
    assert_eq!(c.lookup("eXaMpLe.CoM", NOW), Some([192, 0, 2, 2]), "one entry, updated");
}
