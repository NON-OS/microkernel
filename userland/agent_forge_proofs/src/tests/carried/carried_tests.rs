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
//! A close attempt mended by an edit of one of its files keeps the others:
//! the coder is asked for an edit of the files it is shown, on a worktree
//! put back where the attempt started, and a file it did not edit is
//! written as shown. Benchmark project 32-dijkstra twice edited one file
//! of three and lost the package file beside it. A coder asked for its
//! files whole is not given back the ones it left out, but for a Python
//! file a sealed test imports (import_tests.rs), and a file the answer
//! writes itself is kept as written.

use std::fs;

use agent_forge::agents::{MEND, WHOLE};
use agent_graph::Unit;

use crate::project::{config, run, script};

/// Close: three checks pass and one fails, in two files, the sum wrong.
const TWO: &str = "FILE: src/add.sh\n```\nfor c in a b c; do echo \"ok - $c\" >&2; done\n\
    echo 'FAIL - one' >&2\n. src/sum.sh\nsum \"$1\" \"$2\"\n```\n\
    FILE: src/sum.sh\n```\nsum() { echo $(($1 - $2)); }\n```\n";
/// Far: three checks fail, in the same two files.
const FAR: &str = "FILE: src/add.sh\n```\nfor c in a b c; do echo \"FAIL - $c\" >&2; done\n\
    . src/sum.sh\nsum \"$1\" \"$2\"\n```\nFILE: src/sum.sh\n```\nsum() { echo $(($1 - $2)); }\n```\n";
/// The sum mended, and nothing else.
const SUM: &str = "EDIT: src/sum.sh\n```\n<<<<<<< SEARCH\nsum() { echo $(($1 - $2)); }\n\
    =======\nsum() { echo $(($1 + $2)); }\n>>>>>>> REPLACE\n```\n";

fn tree(s: &crate::scratch::Scratch, path: &str) -> String {
    fs::read_to_string(s.path().join("run/package/tree").join(path)).unwrap_or_default()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_edit_of_one_file_of_a_close_attempt_keeps_the_others() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 2);
    let mut engine = script(&[TWO, SUM]);
    let (outcome, s) = run(&mut engine, &cfg);
    assert!(engine.shown("coder")[1].contains(MEND));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped, "the other file is carried");
    assert!(tree(&s, "src/add.sh").ends_with(". src/sum.sh\nsum \"$1\" \"$2\"\n"));
    assert_eq!(tree(&s, "src/sum.sh"), "sum() { echo $(($1 + $2)); }\n");
}

#[test]
fn a_coder_asked_for_its_files_whole_is_not_given_back_the_rest() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 2);
    let whole = "FILE: src/sum.sh\n```\nsum() { echo $(($1 + $2)); }\n```\n";
    let mut engine = script(&[FAR, whole]);
    let (outcome, _s) = run(&mut engine, &cfg);
    assert!(engine.shown("coder")[1].contains(WHOLE));
    assert!(!outcome.unwrap_or_else(|e| panic!("{e}")).shipped, "src/add.sh was left out");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_file_the_mend_writes_itself_is_kept_as_written() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 2);
    let own = format!(
        "{SUM}EDIT: src/add.sh\n```\n<<<<<<< SEARCH\necho 'FAIL - one' >&2\n=======\n\
         echo 'mended' >&2\n>>>>>>> REPLACE\n```\n"
    );
    let mut engine = script(&[TWO, &own]);
    let (outcome, s) = run(&mut engine, &cfg);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let add = tree(&s, "src/add.sh");
    assert!(add.contains("echo 'mended'") && !add.contains("FAIL - one"), "{add}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_files_carried_are_those_of_the_attempt_shown_not_the_latest() {
    let mut cfg = config(false);
    cfg.limit.set(Unit::Attempts, 3);
    let stop = FAR.replace(". src/sum.sh", "exit 3\n. src/sum.sh");
    let mut engine = script(&[TWO, &stop, SUM]);
    let (outcome, s) = run(&mut engine, &cfg);
    let told = &engine.shown("coder")[2];
    assert!(told.contains("put aside") && told.contains(MEND), "{told}");
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped, "the shown add.sh is carried");
    assert!(tree(&s, "src/add.sh").contains("FAIL - one"));
}
