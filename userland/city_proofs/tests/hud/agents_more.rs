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

//! The agents panel in Command mode says when the room cuts the list short:
//! its head names which agents are in view and how many there are, so a
//! person sees more follow. With every agent in view it says nothing more.

use super::city::hud::agents::more;

#[test]
fn a_list_cut_short_says_more_agents_follow() {
    assert_eq!(more(0, 12, 16).as_deref(), Some("1-12 of 16"));
    assert_eq!(more(4, 12, 16).as_deref(), Some("5-16 of 16"));
    assert_eq!(more(0, 1, 2).as_deref(), Some("1-1 of 2"));
}

#[test]
fn a_list_shown_whole_has_no_mark() {
    assert_eq!(more(0, 16, 16), None);
    assert_eq!(more(0, 3, 3), None);
    assert_eq!(more(0, 0, 0), None);
}
