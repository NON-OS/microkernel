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
//! A written line that checks for int with isinstance is named when the
//! call that did not raise passes a bool; a check that names bool, a call
//! with no bool, a report with no such call, a commented line, a test
//! file and a file that is no Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 47-calc-rpc wrote, cut to the lines that matter.
const SERVER: &str = "def mul(params):\n    # isinstance(p, int) was here\n    \
    if len(params) != 2 or not all(isinstance(p, (int, float)) for p in params):\n        \
    raise InvalidParams()\n    if not isinstance(params, list):\n        \
    return int(params[0])\n";

/// The block the forge quoted from the sealed test of that run.
const QUOTED: &str = "The call that did not raise, as the sealed test makes it:\n\
    tests/sealed/test_calc_rpc.py line 95:\n        with pytest.raises(RPCError) as e:\n            \
    c.call(\"mul\", True, 2)\n        assert e.value.code == -32602\n\nTrue in another part\n";

fn told(text: &str, path: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

#[test]
fn an_int_check_a_bool_passes_is_named() {
    let said = told(SERVER, "src/calcrpc/server.py", QUOTED);
    let want = "The call that did not raise passes True, and bool is a subclass of int in \
                Python, so isinstance(True, int) is True. In src/calcrpc/server.py, line 3, `if \
                len(params) != 2 or not all(isinstance(p, (int, float)) for p in params):` lets \
                it through.";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("subclass of int").count(), 1, "{said}");
    let twice = format!("{SERVER}    if not all(isinstance(p, int) for p in params):\n");
    let said = told(&twice, "src/calcrpc/server.py", QUOTED);
    assert_eq!(said.matches("subclass of int").count(), 1, "{said}");
    assert_eq!(said.matches("Reject a bool first").count(), 1, "{said}");
    assert!(said.contains("it through.\nIn src/calcrpc/server.py, line 7, `if not all("), "{said}");
    assert!(!said.contains("read the same"), "{said}");
    let alike = format!(
        "{SERVER}    if len(params) != 2 or not all(isinstance(p, (int, float)) for p in \
         params):\n"
    );
    let said = told(&alike, "src/calcrpc/server.py", QUOTED);
    assert!(said.contains("(int, float)). Some of these lines read the same"), "{said}");
    let false_call = QUOTED.replace("True, 2", "2, False");
    assert!(told(SERVER, "s.py", &false_call).contains("passes False"));
}

#[test]
fn checks_of_bool_other_calls_and_files_say_nothing() {
    let named =
        SERVER.replace("(int, float)) for", "(int, float)) and not isinstance(p, bool) for");
    let numbers = QUOTED.replace("True, 2", "1, 2");
    let unquoted = QUOTED.replace("The call that did not raise", "The call");
    for (text, path, report) in [
        (named.as_str(), "s.py", QUOTED),
        (SERVER, "s.py", numbers.as_str()),
        (SERVER, "s.py", unquoted.as_str()),
        (SERVER, "tests/s.py", QUOTED),
        (SERVER, "s.txt", QUOTED),
    ] {
        assert!(!told(text, path, report).contains("subclass of int"), "{path} {report}");
    }
}
