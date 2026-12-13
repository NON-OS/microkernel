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
//! A Python request handler class whose __init__ sets data on self is
//! A line the program printed to the stderr a test shows is traced to the
//! line of code that prints it, with the condition it sits under and the
//! arguments the test ran it with; short literals, comments, tracebacks
//! and files taken away say nothing.

use agent_forge::forge::{printed, red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 25-csv-sum wrote, cut to its main: argv read by position, so the
/// delimiter is the flag itself.
const CSVSUM: &str = "import sys\n\ndef main():\n    file_path = sys.argv[1]\n    \
    delimiter = sys.argv[3] if len(sys.argv) > 3 else ','\n    if len(delimiter) != 1:\n        \
    print(f\"error: delimiter must be a single character\", file=sys.stderr)\n        \
    sys.exit(1)\n    for i, row in enumerate(rows, start=2):\n        if bad(row):\n            \
    sys.stderr.write(f\"error: row {i}: bad value '{row[1]}'\\n\")\n";

/// The pytest line that shows the process, as 25-csv-sum showed it.
const SHOWN: &str = "r          = CompletedProcess(args=['/usr/local/bin/python3', '-m', \
    'csvsum', '/tmp/semi.csv', 'b', '--delimiter', ';'], returncode=1, stdout='', \
    stderr='error: delimiter must be a single character\\n')";

#[test]
fn a_line_the_program_printed_is_traced_to_its_code_and_condition() {
    let said = printed(&[file("src/csvsum.py", CSVSUM)], SHOWN);
    assert!(
        said.contains(
            "`error: delimiter must be a single character` itself: line 7 of src/csvsum.py"
        ),
        "{said}"
    );
    assert!(said.contains(", under `if len(delimiter) != 1:`"), "{said}");
    let ran =
        "['/usr/local/bin/python3', '-m', 'csvsum', '/tmp/semi.csv', 'b', '--delimiter', ';']";
    assert!(said.contains(&format!("The test ran it as {ran}.")), "{said}");
    let told = red(&[file("src/csvsum.py", CSVSUM)], &Applied::default(), "", SHOWN, None);
    assert!(told.contains(&said), "{told}");
}

#[test]
fn a_field_of_a_format_string_stands_for_any_text() {
    let shown = "stderr=\"error: row 3: bad value 'x7'\\n\"";
    let said = printed(&[file("src/csvsum.py", CSVSUM)], shown);
    assert!(said.contains("line 11 of src/csvsum.py"), "{said}");
    assert!(said.contains(", under `if bad(row):`") && !said.contains("ran it as"), "{said}");
    let twice = file("a.py", "print(f'ab-ab-{n}ab-ab-')\n");
    assert_eq!(printed(&[twice], "stderr='ab-ab-7'"), "", "each fixed part is read once");
    let swapped = "stderr='bad value x7: error: row 3'";
    assert_eq!(printed(&[file("src/csvsum.py", CSVSUM)], swapped), "");
}

#[test]
fn short_literals_comments_and_tracebacks_say_nothing() {
    let short = file("a.py", "if x:\n    print('abc def')\n");
    assert_eq!(printed(&[short], "stderr='abc def'"), "");
    let long = file("a.py", "if x:\n    print('abc defg')\n");
    assert!(printed(&[long], "stderr='abc defg'").contains("line 2 of a.py"));
    let comment = file("a.py", "x = 1  # 'error: delimiter must be a single character'\n");
    assert_eq!(printed(&[comment], SHOWN), "");
    let trace =
        "stderr='Traceback (most recent call last):\\nerror: delimiter must be a single character'";
    assert_eq!(printed(&[file("src/csvsum.py", CSVSUM)], trace), "");
    assert_eq!(
        printed(
            &[file("src/csvsum.py", CSVSUM)],
            "stdout='error: delimiter must be a single character'"
        ),
        ""
    );
}

#[test]
fn quotes_inside_a_literal_and_files_taken_away_are_read_past() {
    let gone = Change { path: "old.py".into(), before: Some(b"x".to_vec()), after: None };
    let quoted = file("b.sh", "echo \"say \\\"stop\\\" # now\" >&2\necho 'the end of it' >&2\n");
    let said = printed(&[gone, quoted], "stderr='the end of it'");
    assert!(said.contains("line 2 of b.sh, `echo 'the end of it' >&2`."), "{said}");
    let said = printed(
        &[file("b.sh", "echo \"say \\\"stop\\\" # now\" >&2\n")],
        "stderr='say \"stop\" # now'",
    );
    assert!(said.contains("line 1 of b.sh"), "{said}");
    let hash = file("a.py", "print(\"a \\\" # b\", \"the end of it here\")\n");
    assert!(printed(&[hash], "stderr='the end of it here'").contains("line 1 of a.py"));
}

#[test]
fn the_condition_is_the_nearest_line_less_indented_that_opens_a_block() {
    let code =
        "if x:\n    a = 1\n\n    print('a long message')\nm = [\n    'the other message',\n]\n";
    let said = printed(&[file("a.py", code)], "stderr='a long message'");
    assert!(said.contains("line 4 of a.py, `print('a long message')`, under `if x:`."), "{said}");
    let said = printed(&[file("a.py", code)], "stderr='the other message'");
    assert!(said.contains("line 6 of a.py, `'the other message',`."), "{said}");
}
