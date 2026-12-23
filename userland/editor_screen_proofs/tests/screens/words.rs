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

//! The editor's counts read as a person says them: one match, not one
//! matches.

use editor_screen_proofs::editor::statusbar::matches;

#[test]
fn the_find_count_says_one_match_and_many_matches() {
    assert_eq!(matches(0), "0 matches");
    assert_eq!(matches(1), "1 match");
    assert_eq!(matches(7), "7 matches");
}
