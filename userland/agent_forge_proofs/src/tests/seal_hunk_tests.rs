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

//! A hunk that misses because it searches for the lines of a sealed test,
//! under the name of a file of the coder, is told as such: the test is
//! fixed and the file is what to change. A hunk that misses for any other
//! reason is told only that it missed.

use agent_forge::forge::Applied;

use crate::project::{config, run, script, BAD, GOOD, SEALED, TEST};

/// The line of the sealed test, searched for in the script of the coder:
/// what 19-event-emitter did with an assertion of its test, twice.
fn of_test() -> String {
    format!("EDIT: src/add.sh\n```\n<<<<<<< SEARCH\n{TEST}=======\ntrue\n>>>>>>> REPLACE\n```\n")
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_hunk_of_the_sealed_tests_lines_is_told_as_one() {
    let mut engine = script(&[BAD, &of_test(), GOOD]);
    let (outcome, _s) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let told = &engine.shown("coder")[2];
    let want = format!("An EDIT hunk of src/add.sh searches for lines of the sealed test {SEALED}");
    assert!(told.contains(&want), "{told}");
    assert!(told.contains("These EDIT hunks did not apply"), "still told it missed: {told}");
}

#[test]
fn only_a_hunk_every_line_of_which_is_the_tests_names_it() {
    let sealed = vec![(SEALED.to_string(), format!("# adds\n  {TEST}"))];
    let mut a = Applied::default();
    a.miss("src/add.sh".into(), 0, TEST, &sealed, None);
    a.miss("src/add.sh".into(), 1, TEST, &sealed, None);
    a.miss("src/d.sh".into(), 0, &format!("\n    {TEST}\n"), &sealed, None);
    a.miss("src/b.sh".into(), 0, &format!("{TEST}echo 1\n"), &sealed, None);
    a.miss("src/c.sh".into(), 0, "\n  \n", &sealed, None);
    let pair = |p: &str| (p.to_string(), SEALED.to_string());
    assert_eq!(a.of_seal, [pair("src/add.sh"), pair("src/d.sh")], "once each, trimmed");
    assert_eq!(a.missed.len(), 5, "every miss is still a miss");
    assert_eq!(a.told().matches("searches for lines of the sealed test").count(), 2);
}
