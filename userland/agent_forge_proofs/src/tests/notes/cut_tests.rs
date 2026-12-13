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
//! A file whose parser stops on its last line inside an open bracket is
//! told it was cut off; one with an open bracket in its middle, or with
//! another complaint, is not.

use agent_forge::check::cut;

/// What Python said of a client whose last call was cut off.
const SAID: &str = "  File \"<unknown>\", line 4\n    response = conn.request(\"PATCH\", url, body=json\n                           ^\nSyntaxError: '(' was never closed";

const CUT: &str = "import json\n\ndef complete(base, id):\n    response = conn.request(\"PATCH\", url, body=json\n\n";

#[test]
fn a_file_stopped_in_its_last_line_is_cut_off() {
    let note = cut("src/todoapi/client.py", CUT, SAID).expect("a cut file is named");
    assert!(note.starts_with("src/todoapi/client.py stops at line 4 in the middle of a statement"));
    assert!(note.contains("write the whole file again"));
    let eof = SAID.replace("'(' was never closed", "unexpected EOF while parsing");
    assert!(cut("c.py", CUT, &eof).is_some());
}

#[test]
fn an_open_bracket_before_the_end_is_not_a_cut() {
    let more = format!("{CUT}def other():\n    return 1\n");
    assert_eq!(cut("c.py", &more, SAID), None);
    let other = SAID.replace("'(' was never closed", "invalid syntax");
    assert_eq!(cut("c.py", CUT, &other), None);
    assert_eq!(cut("c.py", CUT, &SAID.replace("line 4", "line 3")), None);
    assert_eq!(cut("c.py", "", SAID), None);
}
