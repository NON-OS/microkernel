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
//! A coder whose edit does not apply: the file stays as it was and the
//! next attempt is told which hunk missed and why. An edit applies to the
//! worktree as the attempt starts, the green tree; a failed attempt
//! files are rewound with it, so an edit of a file no green tree has
//! misses, and the coder writes it whole.

use crate::project::{config, run, script, GOOD};

const MISSES: &str = "EDIT: src/add.sh\n```\n<<<<<<< SEARCH\necho $(($1 - $2))\n=======\necho $(($1 + $2))\n>>>>>>> REPLACE\n```\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_edit_that_misses_is_said_and_the_next_answer_ships() {
    let mut engine = script(&[MISSES, GOOD]);
    let (outcome, _dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let shown = engine.shown("coder");
    assert_eq!(shown.len(), 2, "two attempts");
    assert!(shown[0].contains("EDIT: path/to/file"), "the coder is told how to edit");
    assert!(shown[1].contains("src/add.sh (hunk 1)"), "{}", shown[1]);
    assert!(shown[1].contains("did not apply"), "{}", shown[1]);
}
