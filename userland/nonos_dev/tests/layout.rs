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

//! Where a build leaves the program and its two tags, which `nonos dev
//! grant` and the runner read: three files under out/, none the other.
//! A publish keeps its listing there too, beside the receipt it names.

use nonos_dev::layout::{ceiling_tag, listing, program, receipt, start_tag, trailer, OUT};

#[test]
fn the_program_and_its_two_tags_are_three_files_under_out() {
    assert_eq!(program("notes"), "out/notes");
    assert_eq!(start_tag("notes"), "out/notes.tag");
    assert_eq!(ceiling_tag("notes"), "out/notes.ceiling");
    let all = [program("notes"), start_tag("notes"), ceiling_tag("notes")];
    assert!(all.iter().all(|p| p.starts_with(&format!("{OUT}/"))));
    assert!(all[0] != all[1] && all[1] != all[2] && all[0] != all[2]);
}

#[test]
fn the_listing_sits_beside_the_three_files_another_machine_checks() {
    let four = [program("notes"), trailer("notes"), receipt("notes"), listing("notes")];
    assert_eq!(four[3], "out/notes.listing");
    assert!(four.iter().all(|p| p.starts_with(&format!("{OUT}/notes"))));
    for (i, a) in four.iter().enumerate() {
        assert!(four[i + 1..].iter().all(|b| a != b));
    }
}
