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
//! A program a test ran that failed with a traceback is told as the lines
//! its stderr held, not as the one quoted line pytest shows of it: the
//! frames nearest the error and the error, once. Nothing is added for a
//! stderr with no traceback. A written line that reads sys.argv at a place
//! that holds an option, for the arguments a test gave, is named.

use agent_forge::forge::{new_project, stderr, Built};
use agent_forge::purse::HostKeyring;

use crate::project::{config, APPROVE, KEY};
use crate::scratch::Scratch;
use crate::script::Script;

const RAN: &str = "E        +  where 1 = CompletedProcess(args=['python3', '-m', 'todo'], \
returncode=1, stdout='', stderr='Traceback (most recent call last):\\n  File \"/tmp/wt/src/todo.py\", \
line 80, in <module>\\n    main()\\n    ~~~~^^\\n  File \"/tmp/wt/src/todo.py\", line 16, in add\\n    \
n = max(t.keys(), default=0) + 1\\n        ~~~~~~~~~~~~~~~~~~~~^~~\\nTypeError: can only concatenate \
str (not \"int\") to str\\n').returncode\n";
const TOLD: &str = "\nThe program the test ran failed, and wrote:\n\
Traceback (most recent call last):\n  File \"/tmp/wt/src/todo.py\", line 80, in <module>\n    main()\n\
\x20 File \"/tmp/wt/src/todo.py\", line 16, in add\n    n = max(t.keys(), default=0) + 1\n\
TypeError: can only concatenate str (not \"int\") to str\n";

#[test]
fn the_traceback_a_test_process_wrote_is_told_as_its_lines_once() {
    assert_eq!(stderr(&format!("{RAN}FAILED test_todo.py::test_add - {RAN}")), TOLD);
    let quoted = r#"stderr="Traceback (most recent call last):\n  f()\nValueError: don't\n")"#;
    let told = "Traceback (most recent call last):\n  f()\nValueError: don't\n";
    assert_eq!(stderr(quoted), format!("\nThe program the test ran failed, and wrote:\n{told}"));
    let escaped = quoted.replace('"', "'").replace("don't", r"don\'t");
    assert_eq!(stderr(&escaped), stderr(quoted), "an escaped quote does not close it");
}

#[test]
fn a_long_traceback_is_told_from_its_last_frames_to_the_error() {
    let frames = "  File \\\"/tmp/wt/src/a.py\\\", line 1, in f\\n    f()\\n".repeat(20);
    let long = RAN.replace(
        "Traceback (most recent call last):\\n",
        &format!("Traceback (most recent call last):\\n{frames}"),
    );
    let told = stderr(&long);
    assert_eq!(told.lines().count(), 2 + 12, "the head line and twelve lines: {told}");
    assert!(told.ends_with("TypeError: can only concatenate str (not \"int\") to str\n"));
}

#[test]
fn nothing_is_added_without_a_traceback() {
    assert_eq!(stderr(&RAN.replace("Traceback (most recent call last)", "warning")), "");
    assert_eq!(stderr("E   assert 1 == 0\n"), "");
    assert_eq!(stderr("stderr=b'Traceback (most recent call last)'"), "", "bytes are not read");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_coder_whose_tool_failed_in_its_test_is_shown_the_traceback() {
    let s = Scratch::new("stderr");
    let folder = s.path().join("twice");
    let file = |path: &str, text: &str| format!("FILE: {path}\n```\n{text}```\n");
    let path = "tests/sealed/test_twice.py";
    let test = "import subprocess\nimport sys\n\n\ndef test_twice():\n    \
r = subprocess.run([sys.executable, \"-m\", \"twice\", \"2\"], capture_output=True, text=True)\n    \
assert r.returncode == 0 and r.stdout == \"4\\n\"\n";
    let spec = format!("{}{}", file("SPEC.md", "twice N prints 2 N\n"), file(path, test));
    let plan = format!("task twice the tool\nwrites twice src\nproves twice {path}\n");
    let tool = |body: &str| file("src/twice.py", &format!("import sys\n\nprint({body})\n"));
    let mut engine = Script::default().answer("planner", &spec).answer("planner", &plan);
    engine = engine
        .answer("coder", &tool("sys.argv[1] + 2"))
        .answer("coder", &tool("2 * int(sys.argv[1])"));
    engine = engine.answer("reviewer", APPROVE);
    let order = ("In Python, write the tool src/twice.py", folder.as_path());
    let keyring = &mut HostKeyring::default();
    let built = new_project(&mut engine, keyring, &config(false), order, KEY, &mut |_| true);
    assert!(matches!(built, Ok(Some(Built::Ran { ref outcome, .. })) if outcome.shipped));
    let told = &engine.shown("coder")[1];
    assert!(told.contains("The program the test ran failed, and wrote:\nTraceback"), "{told}");
    assert!(
        told.contains("\nTypeError: can only concatenate str (not \"int\") to str\n"),
        "{told}"
    );
}

/// What 25-csv-sum wrote in its third attempt, cut short, and how its test ran.
const ARGV: &str = "def main():\n    column = sys.argv[2]\n    \
                    delimiter = sys.argv[3] if len(sys.argv) > 3 else ','\n";
const SEMI: &str = "r = CompletedProcess(args=['/usr/local/bin/python3', '-m', 'csvsum', \
                    '/tmp/semi.csv', 'b', '--delimiter', ';'], returncode=1, stdout='')\n";

fn red_of(path: &str, text: &str, report: &str) -> String {
    let change =
        agent_forge::tree::Change { path: path.into(), before: None, after: Some(text.into()) };
    agent_forge::forge::red(&[change], &agent_forge::forge::Applied::default(), "", report, None)
}

#[test]
fn an_option_read_by_its_place_in_sys_argv_is_named() {
    let note = "src/csvsum.py, line 3, reads sys.argv[3] as a value: `delimiter = sys.argv[3] if \
                len(sys.argv) > 3 else ','`. The test ran it with the arguments /tmp/semi.csv b \
                --delimiter ;, where sys.argv[3] is the option --delimiter, not a value. Read \
                the arguments with argparse, which finds --delimiter before, between or after \
                the values: parser.add_argument(\"--delimiter\") beside an add_argument for each \
                value, then parser.parse_args().";
    let said = red_of("src/csvsum.py", ARGV, &format!("{SEMI}{SEMI}"));
    assert_eq!(said.matches(note).count(), 1, "{said}");
    let script = SEMI.replace("'-m', 'csvsum'", "'pyrun.py'");
    assert!(red_of("pyrun.py", ARGV, &script).contains("sys.argv[3] is the option"), "a script");
    assert!(!red_of("notes.md", ARGV, SEMI).contains("is the option"), "not Python");
    assert!(!said.contains("line 2, reads sys.argv[2]"), "a value at its place");
    let short = SEMI.replace("'--delimiter'", "'-5'");
    assert!(!red_of("src/csvsum.py", ARGV, &short).contains("is the option"), "a number");
}
