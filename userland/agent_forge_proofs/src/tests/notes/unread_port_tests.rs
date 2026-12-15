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

//! A parameter named port with no default, bound and returned unread, is
//! named when the test was refused its connection: the caller gave it 0.
//! With no refusal, under another name, or with a default other than 0,
//! it says nothing.

use agent_forge::forge::{red, unread, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 44-line-server wrote in attempt six of a later run, cut to the
/// function.
const TYPED: &str = "def start_server(port: int) -> Tuple[int, Callable[[], None]]:\n    \
    if port == 0:\n        port = 0  # Any available port\n    \
    server_socket.bind(('127.0.0.1', port))\n    return port, stop_server\n";

/// The end of what the test said.
const REFUSED: &str = "E       ConnectionRefusedError: [Errno 111] Connection refused\n";

#[test]
fn a_port_with_no_default_is_named_when_the_connection_was_refused() {
    let note = unread(&[file("src/linesrv/server.py", TYPED)], REFUSED);
    assert!(note.contains("In src/linesrv/server.py, line 5 returns port"), "{note}");
    let told = red(&[file("src/linesrv/server.py", TYPED)], &Applied::default(), "", REFUSED, None);
    assert!(told.contains(&note), "the next attempt is told it: {told}");
}

#[test]
fn no_refusal_another_name_or_another_default_says_nothing() {
    assert_eq!(unread(&[file("src/s.py", TYPED)], "E       assert 1 == 2\n"), "");
    let named = TYPED.replace("port", "p");
    assert_eq!(unread(&[file("src/s.py", &named)], REFUSED), "");
    let none = TYPED.replace("port: int)", "port: int = None)");
    assert_eq!(unread(&[file("src/s.py", &none)], REFUSED), "");
}
