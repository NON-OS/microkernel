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

//! An error raised again by a line of the code the coder wrote is told
//! with that line, not as a cause to look for somewhere else; an error
//! raised in a sealed test, or a first failure, is told as before.

use agent_forge::forge::{raiser, red, Applied, SAME};
use agent_forge::tree::Change;

const CODE: &str = "def get_path(data, path, default=None):\n\
    \x20   if not path or '.' in path:\n\
    \x20       raise ValueError(\"Invalid path\")\n\
    \x20   return data\n";

/// The end of the report of the tier-2 run on the dotted path project.
const REPORT: &str = "FAILED tests/sealed/test_dotted_path.py\n\
    data = {'x': 5}, path = 'a.b.1.c'\n\
    >       raise ValueError(\"Invalid path\")\n\
    E       ValueError: Invalid path\n\
    \n\
    src/dotpath.py:3: ValueError\n\
    ============================== 1 failed ===============================\n";

fn wrote(path: &str, text: &str) -> Vec<Change> {
    vec![Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }]
}

#[test]
fn a_repeated_error_raised_by_written_code_is_told_with_its_line() {
    let change = wrote("src/dotpath.py", CODE);
    let first = red(&change, &Applied::default(), "", REPORT, None);
    assert!(!first.contains("same error"), "a first failure is no repeat");
    let second = red(&change, &Applied::default(), "", REPORT, Some(&first));
    let said = "the code that was written raises it: src/dotpath.py line 3, ValueError:\n\
                \x20       if not path or '.' in path:\n\
                \x20           raise ValueError(\"Invalid path\")\n";
    assert!(second.contains(said), "{second}");
    assert!(!second.contains("somewhere else"), "{second}");
}

#[test]
fn an_error_raised_elsewhere_is_told_as_before() {
    let sealed = REPORT.replace("src/dotpath.py:3: ValueError", "tests/sealed/t.py:3: ValueError");
    let change = wrote("src/dotpath.py", CODE);
    let first = red(&change, &Applied::default(), "", &sealed, None);
    let second = red(&change, &Applied::default(), "", &sealed, Some(&first));
    assert!(second.contains("look for its cause somewhere else"), "{second}");
    assert_eq!(raiser(&change, &sealed), None);
    for at in ["src/dotpath.py:9: ValueError", "src/dotpath.py:0: ValueError"] {
        assert_eq!(raiser(&change, &REPORT.replace("src/dotpath.py:3: ValueError", at)), None);
    }
    let frame = REPORT.replace("src/dotpath.py:3: ValueError", "src/dotpath.py:3: in get_path");
    assert_eq!(raiser(&change, &frame), None, "a frame names no error");
    let chained = REPORT.replace("\nsrc/", "\nsrc/dotpath.py:4: KeyError\nsrc/");
    let last = raiser(&change, &chained).expect("the error raised last");
    assert!(last.contains("line 3, ValueError"), "{last}");
    let first = raiser(&change, &REPORT.replace(":3:", ":1:")).expect("line one");
    assert!(first.contains("line 1, ValueError:\n    def get_path"), "{first}");
}

/// The decoder of the tier-1 run-length run on the 16 GB class, which
/// raised on a space four attempts over: the cause is the `if` of the
/// `else` the error is raised in.
const DECODE: &str = "def decode(s):\n\
    \x20   i = 0\n\
    \x20   while i < len(s):\n\
    \x20       count = \"\"\n\
    \x20       if i < len(s) and s[i].isalpha():\n\
    \x20           i += 1\n\
    \n\
    \x20       elif s[i] == \"-\":\n\
    \x20           i += 2\n\
    \x20       else:\n\
    \x20           n = 0\n\
    \x20           raise ValueError(\"Malformed\")\n\
    \x20   return s\n";

#[test]
fn an_error_raised_in_a_branch_is_told_with_the_conditions_before_it() {
    let change = wrote("src/rle.py", DECODE);
    let told = raiser(&change, "src/rle.py:12: ValueError\n").expect("raised in the code");
    let said = "line 12, ValueError:\n\
                \x20           if i < len(s) and s[i].isalpha():\n\
                \x20   ...\n\
                \x20           elif s[i] == \"-\":\n\
                \x20   ...\n\
                \x20           else:\n\
                \x20   ...\n\
                \x20               raise ValueError(\"Malformed\")\n";
    assert!(told.contains(said) && told.contains(SAME), "{told}");
    let looped = raiser(&change, "src/rle.py:4: ValueError\n").expect("in the loop");
    assert!(looped.contains(":\n        while i < len(s):\n            count"), "{looped}");
    let looped = "for c in s:\n    pass\nelse:\n    raise ValueError\n";
    let told = raiser(&wrote("a.py", looped), "a.py:4: ValueError\n").expect("for else");
    assert!(told.contains(":\n    for c in s:\n    ...\n    else:\n        raise"), "{told}");
    let plain = raiser(&change, "src/rle.py:3: ValueError\n").expect("in no branch");
    assert!(plain.contains(":\n        i = 0\n        while"), "{plain}");
}

/// What 45-message-board wrote in attempt four, cut, and what its server thread printed.
const BOARD: &str = "def do_GET(self):\n    query = self.path.split('?')[1]\n";
const THREAD: &str = "Traceback (most recent call last):\n  File \"/tmp/wt/src/board/server.py\", \
    line 2, in do_GET\n  File \"/usr/lib/x.py\", line 9, in f\nIndexError: list index\n";
#[test]
fn an_error_a_server_thread_raised_in_written_code_is_told_with_its_line() {
    let at = |report: &str| raiser(&wrote("src/board/server.py", BOARD), report);
    assert!(at(THREAD).is_some_and(|t| t.contains("line 2, IndexError:\n    def do_GET(self)")));
    for (from, to) in [("board/server", "board/client"), ("IndexError:", "Index:"), ("2,", "9,")] {
        assert_eq!(at(&THREAD.replace(from, to)), None, "{to}");
    }
}
