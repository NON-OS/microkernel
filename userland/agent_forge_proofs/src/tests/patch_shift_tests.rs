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
//! The search lines of a hunk match whole lines, and a hunk whose lines lost
//! or gained indent as a block is moved back to the place it names once,
//! its replace lines moved with it, so the file still parses. A hunk that
//! drops or adds a blank line between the lines it copies still names the
//! place its other lines match once.

use agent_forge::agents::patched;

const BODY: &str = "def stats(text):\n    reader = rows(text)\n    header = next(reader)\n    \
                    return header\n";

fn h(search: &str, replace: &str) -> (String, String) {
    (search.to_string(), replace.to_string())
}

#[test]
fn replace_lines_take_the_indent_the_search_lines_were_found_at() {
    // As a coder wrote it in a Python benchmark: the lines without indent.
    let hunk = h(
        "header = next(reader)\n",
        "if not reader:\n    raise ValueError(\"no header\")\nheader = next(reader)\n",
    );
    assert_eq!(
        patched(BODY, &[hunk]).unwrap(),
        "def stats(text):\n    reader = rows(text)\n    if not reader:\n        \
         raise ValueError(\"no header\")\n    header = next(reader)\n    return header\n"
    );
    let deeper = h("        header = next(reader)\n", "        header = list(reader)[0]\n");
    let got = patched(BODY, &[deeper]).unwrap();
    assert!(got.contains("\n    header = list(reader)[0]\n"), "{got}");
}

#[test]
fn a_block_moves_whole_with_its_blank_lines_and_lines_further_out() {
    let file = "class A:\n    def f(self):\n        x = 1\n\n        return x\n";
    let hunk = h("    x = 1\n\n    return x\n", "    x = 2\n\n    return x\ny = 3\n");
    assert_eq!(
        patched(file, &[hunk]).unwrap(),
        "class A:\n    def f(self):\n        x = 2\n\n        return x\n    y = 3\n"
    );
}

#[test]
fn search_lines_match_whole_lines_and_one_place() {
    assert_eq!(patched("y = x = 1\n", &[h("x = 1\n", "x = 2\n")]), Err(0), "inside a line");
    let twice = "if a:\n    go()\nif b:\n        go()\n";
    assert_eq!(patched(twice, &[h("go()\n", "stop()\n")]), Err(0), "two places once moved");
    let blank_apart = "if a:\n    go()\n    stop()\n";
    assert_eq!(patched(blank_apart, &[h("go()\n\nstop()\n", "x\n")]), Err(0));
    assert_eq!(patched(BODY, &[h("\n", "x\n")]), Err(0), "blank lines name no place");
}

#[test]
fn a_blank_line_dropped_or_added_in_the_search_still_names_one_place() {
    let file = "    else:\n        send(b\"ERR\")\n\nsubscribers = {}\nlock = Lock()\n";
    let dropped = h(
        "    else:\n        send(b\"ERR\")\nsubscribers = {}\n",
        "    else:\n        x()\nsubscribers = {}\n",
    );
    assert_eq!(
        patched(file, &[dropped]).unwrap(),
        "    else:\n        x()\nsubscribers = {}\nlock = Lock()\n"
    );
    let added = h("subscribers = {}\n\nlock = Lock()\n", "lock = Lock()\n");
    assert_eq!(
        patched(file, &[added]).unwrap(),
        "    else:\n        send(b\"ERR\")\n\nlock = Lock()\n"
    );
    let twice = "a()\n\nb()\na()\nb()\n";
    assert_eq!(patched(twice, &[h("a()\nb()\nc()\n", "x\n")]), Err(0), "nowhere");
    let spaced = "a()\n\nb()\nc()\na()\n\n\nb()\n";
    assert_eq!(patched(spaced, &[h("a()\n\n\n\nb()\n", "x\n")]), Err(0), "two places");
    assert_eq!(patched("a()\n", &[h("a()\n\nb()\n", "x\n")]), Err(0), "past the end");
    assert_eq!(patched("\n", &[h("\n\n", "x\n")]), Err(0), "blank lines in a blank file");
}
