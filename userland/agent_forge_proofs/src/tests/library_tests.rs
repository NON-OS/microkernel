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
//! A pytest report is told without the source and locals of its frames in
//! the Python library: each keeps its `>` line, its `E` lines and the line
//! naming its file, and the frames of the test and of the code under test
//! are kept whole. Benchmark project 42-todo-api, attempt six, was told the
//! docstring and locals of socket.create_connection and none of its code.

use agent_forge::check::quiet;

use super::build_tests::tested;

const JSON: &str = "import json\n\ndef load(text):\n    return json.loads(text)\n\n\
    def test_load():\n    doc = '{'\n    assert load(doc) == {}\n";

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_body_of_a_library_frame_is_not_told_and_the_code_is() {
    let (o, _) = tested("test_js.py", JSON);
    assert!(!o.passed && o.output.contains("Decode a JSON document"), "{}", o.output);
    let told = quiet(&o.output);
    for kept in [
        "E           json.decoder.JSONDecodeError: Expecting property name",
        ">           obj, end = self.scan_once(s, idx)",
        "test_js.py:4: in load",
        "    return json.loads(text)",
        "        text       = '{'",
        "doc        = '{'",
    ] {
        assert!(told.contains(kept), "{kept} is kept: {told}");
    }
    let raised = |l: &str| l.contains("json/decoder.py:") && l.ends_with(": JSONDecodeError");
    assert!(told.lines().any(raised), "the line the library raised from is kept: {told}");
    for left in ["Decode a JSON document", "cls        = None", "def raw_decode"] {
        assert!(!told.contains(left), "{left} is left out: {told}");
    }
}

/// A short frame of the library, a long one, and a long frame of the code.
const FRAMES: &str = "src/app.py:4: in load\n    return json.loads(text)\n        \
    text = '{'\n/usr/lib/python3.12/json/__init__.py:346: in loads\n    return \
    _default_decoder.decode(s)\n        s = '{'\n_ _ _ _ _ _ _ _\n\n    def raw_decode(self):\n\
    >       raise JSONDecodeError(err)\nE       json.decoder.JSONDecodeError: bad\n\nidx = 0\n\
    /usr/lib/python3.12/json/decoder.py:355: JSONDecodeError\n----- Captured stderr call -----\nboom\n";

#[test]
fn short_and_long_frames_of_the_library_keep_their_marks() {
    let told = quiet(FRAMES);
    let want = "src/app.py:4: in load\n    return json.loads(text)\n        text = '{'\n\
                /usr/lib/python3.12/json/__init__.py:346: in loads\n_ _ _ _ _ _ _ _\n\
                >       raise JSONDecodeError(err)\nE       json.decoder.JSONDecodeError: bad\n\
                /usr/lib/python3.12/json/decoder.py:355: JSONDecodeError\n----- Captured stderr call -----\nboom\n";
    assert_eq!(told, want);
    let venv = FRAMES.replace("/usr/lib/python3.12", "/opt/venv/lib/python3.12/site-packages");
    assert!(!quiet(&venv).contains("idx = 0"), "a package installed beside the library");
    let own = FRAMES.replace("/usr/lib/python3.12/json/decoder.py", "src/decoder.py");
    assert!(quiet(&own).contains("    def raw_decode(self):\n"), "a long frame of the code");
    let ended = "/usr/lib/python3.12/x.py:1: in f\n    body\n===== short test summary =====\n\
                 FAILED t.py::t - E: x\n";
    assert_eq!(
        quiet(ended),
        "/usr/lib/python3.12/x.py:1: in f\n===== short test summary =====\nFAILED t.py::t - E: x\n"
    );
    for named in [
        "  in /usr/lib/python3.12/x.py:1: in f",
        "/usr/lib/python3.12/x.py:n: in f",
        "/usr/lib/python3.12/x.py:: in f",
    ] {
        let text = format!("{named}\n    body\n");
        assert_eq!(quiet(&text), text, "a line that names no frame");
    }
}
