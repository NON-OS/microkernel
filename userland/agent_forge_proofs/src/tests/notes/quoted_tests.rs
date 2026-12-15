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

//! A caught KeyError written out with str() or in an f-string is named
//! with its line when the test got a text in quotes inside quotes; another
//! error, no name, a line outside the except, a report with no such text
//! or a file that is not Python says nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 41-kv-store wrote in attempt six of a run, cut down.
const SERVER: &str = "class H:\n    def do_GET(self):\n        try:\n            \
    v = self.server.store[k]\n        except KeyError as e:\n# not there\n\n            \
    self.send_response(404)\n            \
    self.wfile.write(json.dumps({\"error\": str(e)}).encode())\n        \
    self.log(str(e))\n";

/// Its report, cut down.
const REPORT: &str = ">       assert st == 404 and body == {\"error\": \"not found\"}\n\
    E       assert (404 == 404 and {'error': \"'not found'\"} == {'error': 'not found'}\n";

fn told(path: &str, text: &str, report: &str) -> String {
    let after = Some(text.as_bytes().to_vec());
    let change = Change { path: path.into(), before: None, after };
    red(&[change], &Applied::default(), "", report, None)
}

#[test]
fn a_caught_key_error_written_out_is_named_with_its_line() {
    let said = told("src/kv/server.py", SERVER, REPORT);
    let want = "In src/kv/server.py, line 9, `self.wfile.write(json.dumps({\"error\": \
                str(e)}).encode())` writes out a caught KeyError, and KeyError gives its \
                message in quotes: str(KeyError(\"not found\")) is \"'not found'\", which is \
                what the test got. Write the text itself, as e.args[0], or raise another \
                error, as LookupError, whose message has no quotes.";
    assert!(said.contains(want), "{said}");
    assert_eq!(said.matches("writes out a caught KeyError").count(), 1, "{said}");
    let both = SERVER.replace("except KeyError as e:", "except (KeyError, ValueError) as err:");
    let f = both.replace("str(e)}", "f\"{err}\"}");
    assert!(told("s.py", &f, REPORT).contains("In s.py, line 9, `self.wfile"), "{f}");
}

#[test]
fn another_error_or_no_quotes_says_nothing() {
    let value = SERVER.replace("except KeyError as e:", "except ValueError as e:");
    let bare = SERVER.replace("except KeyError as e:", "except KeyError:");
    let with = SERVER.replace("except KeyError as e:", "with caught(KeyError) as e:");
    let unnamed = SERVER
        .replace("except KeyError as e:", "except KeyError as :")
        .replace("str(e)}", "str()}");
    let plain = REPORT.replace("\"'not found'\"", "'other'");
    let mixed = REPORT.replace("\"'not found'\"", "\"'it's'\"");
    let empty = REPORT.replace("\"'not found'\"", "\"''\"");
    for (path, text, report) in [
        ("s.py", value.as_str(), REPORT),
        ("s.py", bare.as_str(), REPORT),
        ("s.py", with.as_str(), REPORT),
        ("s.py", unnamed.as_str(), REPORT),
        ("s.py", SERVER, plain.as_str()),
        ("s.py", SERVER, mixed.as_str()),
        ("s.py", SERVER, empty.as_str()),
        ("s.txt", SERVER, REPORT),
    ] {
        let said = told(path, text, report);
        assert!(!said.contains("caught KeyError"), "{text}\n{report}\n{said}");
    }
    let removed = Change { path: "s.py".into(), before: None, after: None };
    let said = red(&[removed], &Applied::default(), "", REPORT, None);
    assert!(!said.contains("caught KeyError"), "{said}");
}
