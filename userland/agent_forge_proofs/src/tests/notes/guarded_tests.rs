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

//! A test that timed out waiting for an answer the code sends only inside
//! an `if` with no else is told that line and its `if`; an `if` with an
//! else, a dispatch branch, an answer that starts otherwise or a file that
//! is not Python says nothing more.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 50-pubsub was told in attempt six of a run, cut down.
const REPORT: &str = "    def test_raw_protocol(port):\n        b.send(\"PUB sports goal\")\n\
    >       assert b.line() == \"OK 0\\n\"\n>           return self._sock.recv_into(b)\n\
    E           TimeoutError: timed out\n";

/// What it wrote, cut down.
const SERVER: &str = "def process(sock, line):\n    parts = line.split()\n    \
    if parts[0] == \"SUB\":\n        sock.sendall(b\"OK\\n\")\n    \
    elif parts[0] == \"PUB\":\n        topic = parts[1]\n        with lock:\n            \
    if topic in subscribers:\n                for s in subscribers[topic]:\n                    \
    s.sendall(b\"MSG\\n\")\n\n                # count\n                \
    sock.sendall(f\"OK {len(subscribers[topic])}\\n\".encode())\n    else:\n        \
    sock.sendall(b\"ERR\\n\")\n";

fn told(path: &str, text: &str, report: &str) -> String {
    let after = Some(text.as_bytes().to_vec());
    let change = Change { path: path.into(), before: None, after };
    red(&[change], &Applied::default(), "", report, None)
}

#[test]
fn an_answer_sent_only_inside_an_if_is_named_with_its_if() {
    let said = told("src/pubsub/server.py", SERVER, REPORT);
    let want = "In src/pubsub/server.py, line 13, `sock.sendall(f\"OK \
                {len(subscribers[topic])}\\n\".encode())` sends that answer only inside `if \
                topic in subscribers:` at line 8, which has no else: when the condition is \
                False, as it was for this request, the server sends nothing. Answer on that \
                path too.";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("sends that answer").count(), 1, "{said}");
    let single = SERVER.replace("f\"OK {", "f'OK {").replace("}\\n\".encode", "}\\n'.encode");
    assert!(told("s.py", &single, REPORT).contains("at line 8, which"));
    let bytes = REPORT.replace("== \"OK 0", "== b\"OK 0");
    let written = SERVER.replace("sock.sendall(f\"OK", "sock.wfile.write(f\"OK");
    assert!(told("s.py", &written, &bytes).contains("at line 8, which"));
    let sent = SERVER.replace("sock.sendall(f\"OK", "sock.send(f\"OK");
    assert!(told("s.py", &sent, REPORT).contains("at line 8, which"));
    let noted = SERVER.replace("                # count\n", "# count\n");
    assert!(told("s.py", &noted, REPORT).contains("at line 8, which"), "{noted}");
    let sibling = SERVER.replace("                # count\n", "                if n: log(n)\n");
    assert!(told("s.py", &sibling, REPORT).contains("at line 8, which"), "{sibling}");
}

#[test]
fn an_answer_on_every_path_or_another_answer_says_nothing_more() {
    let held = SERVER.replace(
        "    else:\n        sock.sendall(b\"ERR",
        "            else:\n                sock.sendall(b\"ERR",
    );
    let elif = SERVER.replace(
        "    else:\n        sock.sendall(b\"ERR",
        "            elif x:\n                sock.sendall(b\"ERR",
    );
    let sub = REPORT.replace("== \"OK 0", "== \"OK");
    let other = REPORT.replace("== \"OK 0", "== \"OKAY 0");
    let bare = REPORT.replace("== \"OK 0\\n\"", "== OK");
    let deffed = SERVER.replace(
        "                # count\n                sock.sendall(",
        "                def g():\n                    sock.sendall(",
    );
    let looped = SERVER.replace(
        "            if topic in subscribers:\n",
        "            if quiet:\n                pass\n            for t in [topic]:\n",
    );
    let commented = held.replace("            else:", "# other\n            else:");
    let named = SERVER.replace("f\"OK {", "f\"OK_B {");
    let underscored = REPORT.replace("== \"OK 0", "== \"OK_A 0");
    let newline = SERVER.replace("f\"OK {len(subscribers[topic])}\\n\".encode()", "b\"\\n\"");
    let empty = REPORT.replace("== \"OK 0\\n\"", "== \"\\n\"");
    for (path, text, report) in [
        ("s.py", held.as_str(), REPORT),
        ("s.py", elif.as_str(), REPORT),
        ("s.py", SERVER, sub.as_str()),
        ("s.py", SERVER, other.as_str()),
        ("s.py", SERVER, bare.as_str()),
        ("s.txt", SERVER, REPORT),
        ("s.py", deffed.as_str(), REPORT),
        ("s.py", looped.as_str(), REPORT),
        ("s.py", commented.as_str(), REPORT),
        ("s.py", named.as_str(), underscored.as_str()),
        ("s.py", newline.as_str(), empty.as_str()),
        ("s.py", &SERVER.replace("sock.sendall(f\"OK", "sock.put(f\"OK"), REPORT),
    ] {
        let said = told(path, text, report);
        assert!(!said.contains("sends that answer"), "{text}\n{report}\n{said}");
    }
}
