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

//! A note told to the attempt before as well is named by how it starts;
//! a first attempt, a note not told before or an attempt with no note
//! says nothing of it.

use agent_forge::forge::{red, Applied, RETOLD, SAME, STILL};
use agent_forge::tree::Change;
use agent_graph::Unit;

use crate::project::{config, run, script, BAD, GOOD};

/// A class with a method written twice, which draws a note on its own.
const TWICE: &str = "class A:\n    def x(self):\n        pass\n    def x(self):\n        pass\n";

/// The note that class draws.
const NOTE: &str = "In src/a.py, class A defines x() twice, at lines 2 and 4: the second \
                    replaces the first, so the first is never called. Keep one x() that does \
                    the work of both.";

fn told(text: &str, before: Option<&str>) -> String {
    let after = Some(text.as_bytes().to_vec());
    let change = Change { path: "src/a.py".into(), before: None, after };
    red(&[change], &Applied::default(), "", "1 failed", before)
}

#[test]
fn a_note_told_before_is_named_by_how_it_starts() {
    let before = format!("The tests failed:\nE  other\n\n{NOTE}\n");
    let said = told(TWICE, Some(&before));
    let want = format!(
        "\n{RETOLD} `In src/a.py, class A defines x() twice, at lines 2 and 4` as well, and \
         its change did not act on it. Do what that note says.\n"
    );
    assert!(said.ends_with(&want), "{said}");
    let plain = told(TWICE, Some(NOTE.split_once(':').map_or(NOTE, |p| p.0)));
    assert!(!plain.contains(RETOLD), "{plain}");
}

#[test]
fn a_first_attempt_or_a_new_note_says_nothing_of_it() {
    let fine = "class A:\n    def x(self):\n        pass\n";
    for (text, before) in [
        (TWICE, None),
        (TWICE, Some("The tests failed:\nE  other\n")),
        (fine, Some(NOTE)),
        (fine, Some("\n\n")),
    ] {
        assert!(!told(text, before).contains(RETOLD), "{text}\n{before:?}");
    }
}

#[test]
fn an_attempt_after_a_stuck_one_is_told_so_once() {
    let fine = "class A:\n    def x(self):\n        pass\n";
    for before in [format!("x\n{STILL}\n"), format!("{SAME}: y"), format!("{RETOLD} `z`")] {
        let said = told(fine, Some(&before));
        assert!(said.ends_with(&format!("\n{STILL}\n")), "{before}\n{said}");
        assert_eq!(said.matches(STILL).count(), 1, "{said}");
    }
    let report = "E  ValueError: no sum\n";
    let after = Some(fine.as_bytes().to_vec());
    let change = Change { path: "src/a.py".into(), before: None, after };
    let before = format!("{report}\n{STILL}\n");
    let said = red(&[change], &Applied::default(), "", report, Some(&before));
    assert!(said.contains(SAME) && !said.contains(STILL), "{said}");
    let retold = told(TWICE, Some(&format!("{NOTE}\n{STILL}\n")));
    assert!(retold.contains(RETOLD) && !retold.contains(STILL), "{retold}");
    assert!(!told(fine, Some("nothing stuck")).contains(STILL));
}

#[test]
fn a_note_told_before_at_other_lines_is_still_named() {
    for moved in ["lines 3 and 4", "lines 2 and 5", "lines 12 and 14"] {
        let before = NOTE.replace("lines 2 and 4", moved);
        assert!(told(TWICE, Some(&before)).contains(RETOLD), "{before}");
    }
    for (from, other) in [("src/a.py", "src/a2.py"), ("src/a.py", "src/a.pyx"), ("2 and", " and")] {
        let before = NOTE.replace(from, other);
        assert!(!told(TWICE, Some(&before)).contains(RETOLD), "{before}");
    }
}

#[test]
fn a_note_told_before_on_other_code_is_still_named() {
    let before = told("x = 1\nm = re.match('a', 'b')\n", None);
    assert!(before.contains("uses re and never imports it"), "{before}");
    let said = told("m = re.search('c', 'd')\n", Some(&before));
    assert!(said.contains(RETOLD), "{said}");
    let other = told("m = json.loads('1')\n", Some(&before));
    assert!(!other.contains(RETOLD), "{other}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_note_told_two_attempts_back_asks_the_larger_coder() {
    let mut cfg = config(false);
    cfg.coder_up = Some("coder-up".into());
    cfg.limit.set(Unit::Attempts, 4);
    let minus = "FILE: src/add.sh\n```\necho -e $(($1 - $2))\n```\n";
    let times = "FILE: src/add.sh\n```\necho -e $(($1 * $2))\n```\n";
    let mut engine = script(&[minus, BAD, times]).answer("coder-up", GOOD);
    assert!(run(&mut engine, &cfg).0.unwrap_or_else(|e| panic!("{e}")).shipped);
    let asked = engine.asked.iter().map(|(m, _)| m.as_str()).filter(|m| m.starts_with("coder"));
    assert_eq!(asked.collect::<Vec<_>>(), ["coder", "coder", "coder", "coder-up"]);
    assert!(engine.shown("coder-up").concat().contains(RETOLD));
    assert!(!engine.shown("coder")[2].contains(RETOLD), "the note was not told just before");
}
