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

//! `nonos dev prove` refuses, each with its line, a program its trailer
//! does not prove and a receipt naming another program, recipe or trailer.

pub mod support;

use support::proven::{built, built_naming, say};
use support::{OTHER, PROGRAM, RECIPE};

#[test]
fn a_program_recipe_or_trailer_the_build_did_not_make_is_refused() {
    let hex = nonos_dev::recipe_text(&RECIPE);
    let mut other = built(RECIPE);
    other.program = OTHER.to_vec();
    let not =
        |what: &str| format!("nonos dev prove: hello/out/hello is not {what}; build it again");
    assert_eq!(say(&other, hex.as_bytes()), Err(not("the program its trailer proves")));
    let named = Err(not("the program, recipe and trailer its receipt names"));
    let wrong = nonos_dev::recipe_text(&[8; 32]);
    assert_eq!(say(&built(RECIPE), wrong.as_bytes()), named, "another recipe file");
    for (elf, recipe, trailer) in
        [(PROGRAM, [9; 32], None), (PROGRAM, RECIPE, Some([5; 32])), (OTHER, RECIPE, None)]
    {
        let a = built_naming(elf, recipe, trailer);
        assert_eq!(say(&a, hex.as_bytes()), named, "a receipt naming another build");
    }
}
