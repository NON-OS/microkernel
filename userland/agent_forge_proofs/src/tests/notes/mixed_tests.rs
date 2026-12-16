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

//! A name decoded to a str and compared with a bytes literal is named;
//! one compared with a str, one encoded again, a longer name that ends
//! with it, an attribute of that name, a test file and a file that is no
//! Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 44-line-server wrote in attempt four of a run, cut down.
const SERVER: &str = "for line in f:\n    data = line.decode('utf-8')\n    \
    if data == b'\\n':\n        continue\n";

fn told(path: &str, text: &str) -> String {
    let change = Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) };
    red(&[change], &Applied::default(), "", "E   assert '' == 'ERR'\n", None)
}

#[test]
fn a_decoded_line_compared_with_bytes_is_named() {
    let note = told("src/linesrv/server.py", SERVER);
    let want = "In src/linesrv/server.py, line 3, `if data == b'\\n':` compares data with bytes, \
                but line 2 decoded data to a str";
    assert!(note.contains(want), "{note}");
    let other = SERVER.replace("data == b'\\n'", "data != b\"\"");
    assert!(told("s.py", &other).contains("line 3, `if data != b\"\":` compares data"));
    let call = SERVER.replace("if data ==", "if (data ==");
    assert!(told("s.py", &call).contains("compares data with bytes"));
}

#[test]
fn a_str_comparison_or_another_name_says_nothing() {
    let quiet = |path: &str, text: &str| {
        let note = told(path, text);
        assert!(!note.contains("compares data with bytes"), "{text}: {note}");
    };
    quiet("s.py", &SERVER.replace("b'\\n'", "'\\n'"));
    quiet("s.py", &SERVER.replace("    if data", "    data = data.encode()\n    if data"));
    quiet("s.py", &SERVER.replace("line.decode('utf-8')", "line.decode('utf-8').encode()"));
    quiet("s.py", &SERVER.replace("if data ==", "if mydata =="));
    quiet("s.py", &SERVER.replace("if data ==", "if self.data =="));
    quiet("s.py", &SERVER.replace("if data ==", "if raw_data =="));
    quiet("s.py", &SERVER.replace("if data ==", "if data2 =="));
    quiet("tests/s.py", SERVER);
    quiet("s.js", SERVER);
}
