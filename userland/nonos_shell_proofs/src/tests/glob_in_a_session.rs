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

//! A session expands wildcards with the same code the terminal runs
//! (nonos_shell glob), against the directories its host lists: after
//! `$NAME`s and before the words are read, in a command and in a `for`
//! list, quoted words kept, and a host with no filesystem keeps them all.

use crate::kit::{Lines, Script};
use nonos_shell::glob::{MAX_LISTED, TOO_MANY_LISTED};
use nonos_shell::session::Session;

fn tree() -> Script {
    let mut host = Script::default();
    let names =
        [("b.rs", false), ("a.rs", false), (".h.rs", false), ("src", true), ("c.txt", false)];
    let listed = names.iter().map(|(n, d)| (n.as_bytes().to_vec(), *d)).collect();
    host.dirs.insert(Vec::new(), listed);
    host.dirs.insert(b"src/".to_vec(), vec![(b"main.rs".to_vec(), false)]);
    host
}

fn run(host: &mut Script, line: &str) -> (Vec<String>, i32) {
    let mut s = Session::default();
    let mut out = Lines::default();
    s.run_line(line.as_bytes(), &mut out, host);
    (out.text(), s.last_status)
}

fn lines(line: &str) -> Vec<String> {
    run(&mut tree(), line).0
}

#[test]
fn a_command_word_expands_sorted() {
    assert_eq!(lines("echo *.rs"), ["a.rs b.rs"]);
    assert_eq!(lines("echo */*.rs ?.txt"), ["src/main.rs c.txt"]);
    assert_eq!(lines("echo .*.rs"), [".h.rs"]);
}

#[test]
fn quoted_or_unmatched_words_stay_as_typed() {
    assert_eq!(lines("echo '*.rs' \"?.txt\" *.none"), ["*.rs ?.txt *.none"]);
    // A backslash keeps the word as the session read it before wildcards.
    assert_eq!(lines("echo \\*.rs"), run(&mut Script::default(), "echo \\*.rs").0);
    assert_eq!(run(&mut Script::default(), "echo *.rs"), (vec!["*.rs".into()], 0));
}

#[test]
fn a_name_expands_before_the_pattern_is_matched() {
    assert_eq!(lines("set P '*.txt'; echo $P"), ["c.txt"]);
}

#[test]
fn a_for_list_expands() {
    assert_eq!(lines("for f in *.rs; do echo got $f; done"), ["got a.rs", "got b.rs"]);
}

#[test]
fn a_pattern_past_its_bound_fails_the_command() {
    let mut host = Script::default();
    let many = (0..=MAX_LISTED).map(|k| (format!("f{k}").into_bytes(), false)).collect();
    host.dirs.insert(Vec::new(), many);
    let (said, status) = run(&mut host, "echo f*; echo $?");
    assert_eq!(said, [String::from_utf8_lossy(TOO_MANY_LISTED).into_owned(), "1".into()]);
    assert_eq!(status, 0);
}
