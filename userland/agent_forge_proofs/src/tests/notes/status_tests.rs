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
//! A written client line that calls raise_for_status is named when the
//! report holds the HTTPError of a 404: the one a frame of the failure
//! names, else the first. A report with another error, a commented call,
//! a call by another name and a file that is no Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 41-kv-store wrote in attempt six, cut to the lines that matter.
const CLIENT: &str = "import requests\n\nclass KVClient:\n    def get(self, key):\n        \
    # response.raise_for_status() was here\n        \
    response = requests.get(f\"{self.base}/kv/{key}\")\n        \
    response.raise_for_status_now = 0\n        if response.status_code != 204:\n            \
    response.raise_for_status()\n        return response.json()[\"value\"]\n";

/// The line of its report, as pytest wrote it.
const REPORT: &str = "E           requests.exceptions.HTTPError: 404 Client Error: Not Found \
    for url: http://127.0.0.1:42525/kv/k1\n";

fn told(text: &str, path: &str, report: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", report, None)
}

#[test]
fn a_raise_for_status_where_a_404_is_an_answer_is_named() {
    let note = told(CLIENT, "src/kvstore/client.py", REPORT);
    let said = "In src/kvstore/client.py, line 9, `response.raise_for_status()` turns the 404 \
                of a missing key into HTTPError, the error the test got. A 404 is an answer \
                here: test response.status_code == 404 before that call and give what the \
                failed test asks for a missing key, as `raise KeyError(key)` in get or \
                `return False` in delete.";
    assert!(note.contains(said), "{note}");
    assert_eq!(note.matches("turns the 404").count(), 1, "said once");
}

#[test]
fn another_error_or_no_such_call_says_nothing() {
    let other = REPORT.replace("404", "500");
    let none = CLIENT.replace("response.raise_for_status()\n", "pass\n");
    for (text, path, report) in [
        (CLIENT, "src/kvstore/client.py", other.as_str()),
        (none.as_str(), "src/kvstore/client.py", REPORT),
        (CLIENT, "src/kvstore/client.txt", REPORT),
    ] {
        assert!(!told(text, path, report).contains("turns the 404"), "{path}{report}");
    }
}

/// What 41-kv-store wrote in attempt six of a later run, cut down: the call
/// in put comes first, and the frame of the failure is the one in get.
const TWO: &str = "import requests\n\nclass KVClient:\n    def put(self, key, value):\n        \
    r = requests.put(self.url(key), json={\"value\": value})\n        \
    r.raise_for_status()\n\n    def get(self, key):\n        \
    response = requests.get(self.url(key))\n        response.raise_for_status()\n        \
    return response.json()[\"value\"]\n";

#[test]
fn the_call_the_frame_of_the_failure_names_is_the_one_named() {
    let framed =
        format!("src/kvstore/client.py:10: in get\n    response.raise_for_status()\n{REPORT}");
    let note = told(TWO, "src/kvstore/client.py", &framed);
    let said = "In src/kvstore/client.py, line 10 in get, `response.raise_for_status()` turns";
    assert!(note.contains(said), "{note}");
    let elsewhere = framed.replace(":10: in get", ":4: in put");
    let first = told(TWO, "src/kvstore/client.py", &elsewhere);
    assert!(first.contains("line 6, `r.raise_for_status()` turns"), "no call there: {first}");
}
