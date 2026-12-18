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
//! A release Terminal holds neither LocalSign nor ProcessSpawn (only a
//! Each refusal of `nonos dev run` names its own cause: a program the ELF
//! loader cannot map is not sent back to `nonos dev build`, which cannot
//! change it, and a start the kernel did not admit is.

use nonos_dev::run_refused;

#[test]
fn a_program_the_loader_refuses_is_named_and_not_sent_to_rebuild() {
    let line = run_refused("hello", -8);
    assert!(line.contains("cannot load out/hello as a program"), "{line}");
    assert!(line.contains("boot log"), "{line}");
    assert!(!line.contains("nonos dev build"), "{line}");
}

#[test]
fn a_start_not_admitted_asks_for_a_build_and_names_no_loader() {
    let line = run_refused("hello", -13);
    assert!(line.contains("did not admit hello"), "{line}");
    assert!(line.contains("run nonos dev build hello"), "{line}");
    assert!(!line.contains("cannot load"), "{line}");
}

/// A fresh machine left on Only NONOS software has no local root enrolled,
/// and its kernel refuses every start built here with the same EACCES a
/// stale tag gets; a rebuild alone never fixes that one.
#[test]
fn a_start_not_admitted_names_the_setup_answer_that_allows_it() {
    let line = run_refused("hello", -13);
    assert!(line.contains("Also software installed here"), "{line}");
}

#[test]
fn every_refusal_is_one_line_naming_the_command() {
    for rc in [-1, -8, -11, -13, -22] {
        let line = run_refused("hello", rc);
        assert!(line.starts_with("nonos dev run: ") && !line.contains('\n'), "{rc}: {line}");
    }
}
