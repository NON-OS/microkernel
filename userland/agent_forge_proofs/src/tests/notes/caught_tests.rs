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
//! A written Python file that catches KeyError, reads by `.get` and
//! indexes nothing by a key is told that the except never runs; one that
//! indexes by a key, or catches no KeyError, or reads by no `.get`, or is
//! no Python, says nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 25-csv-sum wrote in attempt six, cut to the lines that matter.
const SUM: &str = "from typing import Optional\n\ndef total(rows: list[dict], name: str) -> Optional[float]:\n    \
    t = 0.0\n    # the old read was row[name]\n    for i, row in enumerate(rows):\n        value = row.get(name)\n        \
    t += float(value or 0)\n    return t\n\ndef main():\n    kinds = (ValueError, KeyError)\n    try:\n        \
    print(total(load(sys.argv[1]), sys.argv[2]))\n    # except KeyError as an old note\n    \
    except KeyError:\n        sys.exit(1)\n    print(f\"{t:.2f}\", rows[-1:], rows[ :1])\n";

fn told(text: &str, path: &str) -> String {
    red(&[file(path, text)], &Applied::default(), "", "", None)
}

#[test]
fn a_key_error_no_line_raises_is_told_that_the_except_never_runs() {
    let note = told(SUM, "src/csvsum.py");
    let said = "src/csvsum.py catches KeyError (`except KeyError:`), but no line of it reads a \
                key in a way that raises one: `value = row.get(name)` reads by .get, which \
                gives None for a key that is not there. So that except never runs, and the \
                code goes on with None. Check for the key where it is read, as `if name not in \
                row:`, and fail there.";
    assert!(note.contains(said), "{note}");
    let tuple = SUM.replace("except KeyError:", "except (ValueError, KeyError):");
    assert!(told(&tuple, "a.py").contains("(`except (ValueError, KeyError):`)"), "a tuple");
}

#[test]
fn a_key_read_by_index_no_key_error_or_no_get_says_nothing() {
    for (text, why) in [
        (SUM.replace("row.get(name)", "row[name]"), "indexed by its key"),
        (SUM.replace("row.get(name)", "row.get(name)\n        x = row[ name ]"), "spaced"),
        (SUM.replace("print(f", "print(rows[i].get(name), f"), "a call then an index"),
        (SUM.replace("enumerate(rows)", "enumerate(rows)[name]"), "after a call"),
        (SUM.replace("rows[-1:]", "rows[0][name]"), "after an index"),
        (SUM.replace("print(f", "print(row_[name], f"), "a name with an underscore"),
        (SUM.replace("except KeyError:", "except ValueError:"), "no KeyError"),
        (SUM.replace("row.get(name)", "row.pop(name, None)"), "no .get"),
    ] {
        assert!(!told(&text, "src/csvsum.py").contains("catches KeyError"), "{why}");
    }
    assert!(!told(SUM, "src/csvsum.txt").contains("catches KeyError"), "no Python");
}

#[test]
fn a_get_with_a_default_is_told_it_gives_that_default() {
    let default = SUM.replace("row.get(name)", "row.get(name, '').strip()");
    let note = told(&default, "src/csvsum.py");
    assert!(note.contains("which gives its default for a key that is not there"), "{note}");
    assert!(note.contains("goes on with its default."), "{note}");
    for (get, why) in [
        ("row.get(key(a, b))", "a comma in a call"),
        ("row.get([a, b])", "a comma in a list"),
        ("row.get({a: b, c: d})", "a comma in a dict"),
        ("row.get(\n            name)", "arguments on the next line"),
        ("row.get(name) or f(a, b)", "a comma after the call"),
    ] {
        let note = told(&SUM.replace("row.get(name)", get), "src/csvsum.py");
        assert!(note.contains("which gives None for a key"), "{why}: {note}");
    }
}
