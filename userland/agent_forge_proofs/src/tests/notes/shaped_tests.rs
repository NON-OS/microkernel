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
//! A written line that calls .get on what JSON parsed into a list, a
//! string or a number is told to check the type first; another
//! AttributeError, a frame in no written file and a report with no such
//! error say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 47-calc-rpc wrote in attempt six, cut to the lines that matter.
const SERVER: &str = "def handle_client(conn):\n    request = json.loads(line)\n    \
    response = {\"id\": request.get(\"id\")}\n";

/// The traceback of its server thread, as pytest captured it.
const REPORT: &str = "  Traceback (most recent call last):\n    \
    File \"/tmp/wt/src/calcrpc/server.py\", line 1, in run\n    \
    File \"/tmp/wt/src/calcrpc/server.py\", line 3, in handle_client\n      \
    response = {\"id\": request.get(\"id\")}\n  \
    AttributeError: 'list' object has no attribute 'get'\n";

fn told(report: &str) -> String {
    let change = Change {
        path: "src/calcrpc/server.py".into(),
        before: None,
        after: Some(SERVER.as_bytes().to_vec()),
    };
    red(&[change], &Applied::default(), "", report, None)
}

#[test]
fn a_get_on_json_that_is_no_object_is_told_to_check_the_type() {
    let said = "In src/calcrpc/server.py, line 3, `response = {\"id\": request.get(\"id\")}` \
                calls .get on a list: json.loads gives any JSON value, so a valid line that \
                holds no object is a list, a string or a number. Check isinstance(value, \
                dict) first, and answer a request that is not an object with the error the \
                test asks for.";
    assert!(told(REPORT).contains(said), "{}", told(REPORT));
    assert_eq!(told(&format!("{REPORT}{REPORT}")).matches("calls .get on").count(), 1);
    for shape in ["str", "int", "float", "bool", "NoneType"] {
        let report = REPORT.replace("'list'", &format!("'{shape}'"));
        assert!(told(&report).contains(&format!("calls .get on a {shape}:")), "{shape}");
    }
}

#[test]
fn another_error_or_no_written_frame_says_nothing() {
    let unwritten = REPORT.replace("calcrpc/server.py", "calcrpc/gone.py");
    for report in [
        REPORT.replace("'list'", "'Request'"),
        REPORT.replace("attribute 'get'", "attribute 'items'"),
        REPORT.replace("AttributeError: ", "TypeError: "),
        unwritten,
        REPORT.replace(", in ", " in "),
    ] {
        assert!(!told(&report).contains("calls .get on"), "{report}");
    }
}
