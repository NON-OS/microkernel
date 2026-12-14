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
//! A written handler line that reads Content-Length by index is named
//! when the locals of a failed test show a request sent with no body; a
//! request with a body, a GET, a read with .get, a commented line, a test
//! file and a file that is no Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 46-counter-service wrote, cut to the lines that matter.
const SERVER: &str =
    "    def do_POST(self):\n        # length = self.headers['Content-Length']\n        \
    try:\n            data = json.loads(self.rfile.read(int(self.headers['Content-Length'])))\n";

/// The locals of the frame of its failed test, as pytest showed them.
const LOCALS: &str = "tests/sealed/test_counter_service.py:26: in raw\n        \
    body       = None\n        c          = <http.client.HTTPConnection object at 0x?>\n        \
    method     = 'POST'\n        path       = '/counters/hits/incr'\n        port       = 51995\n";

fn told(text: &str, path: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

#[test]
fn a_length_read_by_index_for_a_bodiless_request_is_named() {
    let said = told(SERVER, "src/counters/server.py", LOCALS);
    let want = "In src/counters/server.py, line 4, `data = \
                json.loads(self.rfile.read(int(self.headers['Content-Length'])))` reads the \
                Content-Length header by index, but the test sent POST /counters/hits/incr \
                with no body";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("by index").count(), 1, "{said}");
    let quoted = SERVER.replace("['Content-Length']", "[\"Content-Length\"]");
    assert!(told(&quoted, "s.py", LOCALS).contains("by index"));
}

#[test]
fn bodies_gets_and_other_files_say_nothing() {
    let with = LOCALS.replace("body       = None", "body       = {'by': 2}");
    let get = LOCALS.replace("'POST'", "'GET'");
    let read =
        SERVER.replace("self.headers['Content-Length']", "self.headers.get('Content-Length', 0)");
    for (text, path, report) in [
        (SERVER, "s.py", with.as_str()),
        (SERVER, "s.py", get.as_str()),
        (read.as_str(), "s.py", LOCALS),
        (SERVER, "tests/s.py", LOCALS),
        (SERVER, "s.txt", LOCALS),
    ] {
        assert!(!told(text, path, report).contains("by index"), "{path} {report}");
    }
}
