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

//! Text sent to a socket is named when the report holds the TypeError of
//! it, and only then: not bytes, not text already encoded, not a variable.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn told(text: &str, report: &str) -> String {
    let after = Some(text.as_bytes().to_vec());
    let c = Change { path: "src/calcrpc/client.py".into(), before: None, after };
    red(&[c], &Applied::default(), "", report, None)
}

/// What 47-calc-rpc wrote in attempt five of a run, cut down.
const CLIENT: &str = "def call(self, request):\n    \
    self.s.sendall(json.dumps(request) + \"\\n\")\n    \
    self.s.sendall(b\"ping\\n\")\n    \
    self.s.send((json.dumps(request) + \"\\n\").encode())\n    \
    self.s.sendall(data)\n";

const REPORT: &str = "FAILED tests/sealed/test_calc_rpc.py::test_client_calls - TypeError: a \
                      bytes-like object is required, not 'str'\n";

#[test]
fn text_sent_to_a_socket_is_named_with_the_error() {
    let note = told(CLIENT, REPORT);
    let want = "In src/calcrpc/client.py, line 2, `self.s.sendall(json.dumps(request) + \
                \"\\n\")` sends text, and a socket takes bytes";
    assert!(note.contains(want), "{note}");
    assert_eq!(note.matches("sends text").count(), 1, "{note}");
    assert!(!told(CLIENT, "TypeError: boom\n").contains("sends text"));
    let after = Some(CLIENT.as_bytes().to_vec());
    let txt = Change { path: "src/calcrpc/client.txt".into(), before: None, after };
    assert!(!red(&[txt], &Applied::default(), "", REPORT, None).contains("sends text"));
}
