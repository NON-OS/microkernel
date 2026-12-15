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

//! A loop that sends and then breaks under no if is named with both lines;
//! a break under an if, a loop that sends nothing, a break in a loop inside
//! it and a file that is not Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 44-line-server wrote in attempt six of a run, cut down.
const SERVER: &str = "def handle(conn):\n    f = conn.makefile(\"rb\")\n    \
    for line in f:\n        command = line.strip()\n        if command == \"QUIT\":\n            \
    response = \"BYE\"\n\n        # answer\n        conn.sendall(response.encode())\n        \
    conn.close()\n        break\n    conn.sendall(b\"x\")\n";

fn told(path: &str, text: &str) -> String {
    let after = Some(text.as_bytes().to_vec());
    let change = Change { path: path.into(), before: None, after };
    red(&[change], &Applied::default(), "", "1 failed", None)
}

#[test]
fn a_loop_that_answers_once_is_named_with_both_lines() {
    let said = told("src/linesrv/server.py", SERVER);
    let want = "In src/linesrv/server.py, line 11, `break` stands in the body of the loop at \
                line 3, `for line in f:`, under no if: the loop ends after its first pass, so \
                it answers one line and the lines after it get no answer. Put the break under \
                the if of the one case that ends the loop, as the command that closes the \
                connection.";
    assert!(said.contains(want), "{said}");
    for (from, to) in [
        ("for line in f:", "while True:"),
        ("for line in f:", "async for line in f:  "),
        ("conn.sendall(response", "conn.send(response"),
        ("conn.sendall(response", "out.write(response"),
    ] {
        let said = told("s.py", &SERVER.replace(from, to));
        assert!(said.contains("line 11, `break` stands"), "{to}\n{said}");
    }
}

#[test]
fn a_break_under_an_if_or_with_nothing_sent_says_nothing() {
    let under = SERVER.replace("        conn.close()\n        break\n", "            break\n");
    let first = "def first(items):\n    for x in items:\n        found = x\n        break\n";
    let inner =
        SERVER.replace("        break\n", "        for x in y:\n            break\n        pass\n");
    let after = SERVER.replace("        break\n", "        pass\n    break\n");
    let unended = SERVER.replace("for line in f:", "for line in f");
    let nested = SERVER.replace("        # answer\n", "    # answer\n");
    let body = "for x in y:\n    send(x)\n    break\n";
    let ended =
        "while True:\n    for x in y:\n        pass\n    if z:\n        conn.send(b)\n        \
                 break\n";
    for text in
        [under.as_str(), first, inner.as_str(), after.as_str(), unended.as_str(), body, ended]
    {
        let said = told("s.py", text);
        assert!(!said.contains("`break` stands"), "{text}\n{said}");
    }
    assert!(told("s.py", &nested).contains("line 11, `break` stands"), "{nested}");
    let twice = SERVER.replace("        break\n", "        break\n        break\n");
    assert_eq!(told("s.py", &twice).matches("`break` stands").count(), 1, "{twice}");
    assert!(!told("s.txt", SERVER).contains("`break` stands"));
}
