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

//! An except that names an error an except above it in the same try
//! already catches is told that it never runs; errors caught once in each
//! try, or by different clauses, say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

/// What 43-url-shortener wrote in attempt five of a run, cut down.
const POST: &str = "class H(BaseHTTPRequestHandler):\n    def do_POST(self):\n        \
    try:\n            code = shorten(url)\n            self.send_response(201)\n        \
    except ValueError as e:\n            self.send_response(400)\n        \
    except ValueError as e:\n            self.send_response(409)\n";

fn told(text: &str) -> String {
    let change = Change { path: "src/s.py".into(), before: None, after: Some(text.into()) };
    red(&[change], &Applied::default(), "", "", None)
}

#[test]
fn an_error_caught_again_in_the_same_try_is_told_it_never_runs() {
    let said = told(POST);
    let want = "In src/s.py, the except at line 8 catches ValueError, which the except at line 6 \
                of the same try catches first, so it never runs and what it sends is never sent. \
                Raise an error of its own for that case, as `class Conflict(Exception): pass`, \
                and catch that in place of ValueError there.";
    assert!(said.contains(want), "{said}");
    let line = "line 8 catches ValueError, which the except at line 6";
    for to in ["(KeyError, ValueError) as e", "(ValueError, KeyError)", "ValueError: return"] {
        let said = told(&POST.replacen("ValueError as e", to, 1));
        assert!(said.contains(line), "{to}: {said}");
    }
    let first = "except ValueError as e:";
    let bare = POST.replacen(
        first,
        &format!("except:\n            pass\n        # x\n\n        {first}"),
        1,
    );
    assert!(told(&bare).contains("line 12 catches ValueError, which the except at line 10"));
}

#[test]
fn errors_caught_once_in_each_try_say_nothing() {
    let second = "    except ValueError as e:\n            self.send_response(409)";
    let other = POST.replacen("ValueError as e", "KeyError", 1);
    let split = POST.replacen(second, &format!("    try:\n            pass\n    {second}"), 1);
    let after = POST.replacen(second, "    else:\n            pass\n        except ValueError:", 1);
    let outer = POST.replacen(&format!("    {second}"), "    except ValueError:\n        pass", 1);
    let bare = POST.replace("except ValueError as e:", "except:");
    for text in [other, split, after, outer, bare] {
        assert!(!told(&text).contains("never runs"), "{text}");
    }
}
