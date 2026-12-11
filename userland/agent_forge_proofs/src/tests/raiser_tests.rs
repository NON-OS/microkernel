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

use agent_forge::forge::{raiser, red, Applied};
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
