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

//! A thread of the code that died while a test ran is named with its
//! deepest written frame, its line and its error; a thread that died in a
//! file not written, in accept() with an OSError, or a traceback with no
//! error line says nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// The warning 47-calc-rpc got in attempt three of a run, cut down.
const SENT: &str =
    "  PytestUnhandledThreadExceptionWarning: Exception in thread Thread-2 (handle_client)\n  \
    Traceback (most recent call last):\n    \
    File \"/usr/local/lib/python3.13/threading.py\", line 995, in run\n      \
    self._target(*self._args, **self._kwargs)\n    \
    File \"/tmp/wt/src/calcrpc/server.py\", line 46, in handle_client\n      \
    conn.sendall(json.dumps(response) + \"\\n\")\n      ~~~~~~~~~~~~^^^^\n  \
    TypeError: a bytes-like object is required, not 'str'\n";

/// The one of attempt six, its error raised in the library below the code.
const PARSED: &str =
    "Exception in thread Thread-5 (handle_client):\nTraceback (most recent call last):\n  \
    File \"/tmp/wt/src/calcrpc/server.py\", line 17, in handle_client\n    \
    request = json.loads(line)\n  \
    File \"/usr/local/lib/python3.13/json/decoder.py\", line 363, in raw_decode\n    \
    raise JSONDecodeError(\"Expecting value\", s, err.value) from None\n\
    json.decoder.JSONDecodeError: Expecting value: line 1 column 1 (char 0)\n";

/// The accept loop woken by a stop that closed its socket.
const STOPPED: &str = "Exception in thread Thread-1 (serve):\n  \
    File \"/tmp/wt/src/calcrpc/server.py\", line 59, in serve\n    \
    conn, addr = server_socket.accept()\nOSError: [Errno 22] Invalid argument\n";

fn told(report: &str) -> String {
    let after = Some(b"import json\n".to_vec());
    let change = Change { path: "src/calcrpc/server.py".into(), before: None, after };
    red(&[change], &Applied::default(), "", report, None)
}

#[test]
fn a_thread_that_died_is_named_with_its_written_line_and_error() {
    let said = told(SENT);
    let want = "A thread of the code died while the test ran: in src/calcrpc/server.py, line \
                46, in handle_client, `conn.sendall(json.dumps(response) + \"\\n\")` raised \
                TypeError: a bytes-like object is required, not 'str'.";
    assert!(said.contains(want), "{said}");
    let deep = told(PARSED);
    let want = "line 17, in handle_client, `request = json.loads(line)` raised \
                json.decoder.JSONDecodeError: Expecting value: line 1 column 1 (char 0).";
    assert!(deep.contains(want), "{deep}");
    let both = told(&format!("{SENT}{SENT}{STOPPED}{PARSED}"));
    assert_eq!(both.matches("A thread of the code died").count(), 2, "{both}");
    let typed = told(&STOPPED.replace("OSError: [Errno 22]", "TypeError: [Errno 22]"));
    assert!(typed.contains("accept()` raised TypeError: [Errno 22]"), "{typed}");
    let bare = STOPPED.replace(
        "conn, addr = server_socket.accept()\nOSError: [Errno 22] Invalid argument",
        "raise KeyError\nException: boom",
    );
    assert!(told(&bare).contains("`raise KeyError` raised Exception: boom."), "{}", told(&bare));
}

#[test]
fn a_thread_outside_the_code_in_accept_or_with_no_error_says_nothing() {
    let elsewhere = SENT.replace("/tmp/wt/src/calcrpc/server.py", "/tmp/wt/src/other.py");
    let unended = SENT.replace("  TypeError: a bytes-like object is required, not 'str'\n", "");
    let plain = SENT.replace("TypeError:", "a note:");
    let unthreaded = SENT.replace("Exception in thread", "Exception in");
    let shadow = SENT.replace("/tmp/wt/src/calcrpc/server.py", "/tmp/wt/xsrc/calcrpc/server.py");
    for report in [STOPPED.to_string(), elsewhere, unended, plain, unthreaded, shadow] {
        assert!(!told(&report).contains("A thread of the code died"), "{report}");
    }
}
