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

//! Each form of bash a strict POSIX sh does not take is named to the next
//! attempt with its line and the POSIX way; the same characters in a
//! comment, between single quotes or after a backslash say nothing.

use agent_forge::forge::{bare, bashisms};
use agent_forge::tree::Change;

fn sh(text: &str) -> String {
    let c = Change { path: "src/a.sh".into(), before: None, after: Some(text.into()) };
    bashisms(&[c])
}

/// One line of bash for each rule, and a word of what it must be told.
const BASH: [(&str, &str); 21] = [
    ("if [[ $a == b* ]]; then echo y; fi", "`[[ ]]` is bash"),
    ("for ((i = 0; i < 3; i++)); do : $i; done", "`(( ))` and `for ((...))` are bash"),
    ("((count++))", "`(( ))` and `for ((...))` are bash"),
    ("c=\"${line:$i:1}\"", "`${var:offset:length}` is bash"),
    ("words=(a b c)", "arrays are bash"),
    ("echo \"${#words[@]}\"", "arrays are bash"),
    ("rev <<< \"$line\"", "`<<<` is bash"),
    ("read -rn1 c", "POSIX `read` takes only `-r`"),
    ("function usage { echo usage; }", "`function name` is bash"),
    ("echo -e \"a\\tb\"", "`echo -e` prints the `-e` itself"),
    ("if [ \"$1\" == \"x\" ]; then exit; fi", "`==` in `[ ]` is bash"),
    ("cmd &> /dev/null", "`&>` is bash"),
    ("echo \"${name^^}\"", "`${var^^}` and `${var,,}` are bash"),
    ("echo \"${name//a/b}\"", "`${var/a/b}` is bash"),
    ("for i in {1..5}; do : $i; done", "`{1..5}` is bash"),
    ("source ./lib.sh", "`source` is bash"),
    ("declare -i n=0", "`declare`, `typeset` and `let` are bash"),
    ("IFS=$'\\n'", "`$'...'` is bash"),
    ("while read line; do : \"$line\"; done", "this `while read` loop can lose input"),
    ("if [ -n \"$a\" ]; then echo \"$best\"; fi", "`echo \"$var\"` can change the text"),
    ("echo ${line}", "`echo \"$var\"` can change the text"),
];

#[test]
fn each_form_of_bash_is_named_with_its_line() {
    for (line, word) in BASH {
        let note = sh(&format!("#!/bin/sh\n# a comment\n{line}\n"));
        assert!(note.contains("src/a.sh is run by a strict POSIX sh"), "{line}: {note}");
        assert!(note.contains(&format!("- line 3: {word}")), "{line}: {note}");
        assert_eq!(note.matches("- line").count(), 1, "{line} is one form: {note}");
    }
}

#[test]
fn posix_forms_that_look_alike_say_nothing() {
    let posix = "#!/bin/sh\n\
        n=$(( (a + b) * 2 )); m=$(((a + b) * 2))\n\
        echo \"${1:-none} ${name:=x} ${#name} ${name%.*} ${name##*/}\"\n\
        x=$(printf '%s' \"$1\" | tr -cd '[[:alpha:]]')\n\
        while IFS= read -r line || [ -n \"$line\" ]; do printf '%s\\n' \"$line\"; done\n\
        if [ \"$a\" = \"$b\" ] && [ \"$n\" -lt 5 ]; then echo \"$@\" >&2; fi\n\
        echo -n no newline; cmd > /dev/null 2>&1; . ./lib.sh\n\
        usage() { echo usage; }\n\
        letter=a; sourced=b; echo \"$letter $sourced\"\n\
        echo \"total: $n\"; echo $((n + 1)); echo \"$why\" >&2\n";
    assert_eq!(sh(posix), "");
}

#[test]
fn what_is_not_code_says_nothing() {
    let quiet = "#!/bin/sh\n\
        # for ((i = 0; i < 3; i++)) is how bash counts; [[ ]] too\n\
        awk '{ for (i = length($0); i > 0; i--) s = s substr($0, i, 1); a[1]=(2); print s }'\n\
        awk '\n  $1 == \"x\" { n++ }\n  END { print n <<< 1 }'\n\
        echo \\[\\[ a \\]\\]\n";
    assert_eq!(sh(quiet), "");
    let python =
        Change { path: "src/a.py".into(), before: None, after: Some("x = [[ 1 ]]".into()) };
    assert_eq!(bashisms(&[python]), "", "only shell scripts are read");
    let removed =
        Change { path: "src/a.sh".into(), before: Some(b"[[ a ]]".to_vec()), after: None };
    assert_eq!(bashisms(&[removed]), "");
}

#[test]
fn bare_code_keeps_its_lines_and_its_double_quotes() {
    let text = "a='x # y'\necho \"$b # c\" # d\nprintf '%s\\n' \\\n  \"${e}\"\n";
    let bare = bare(text);
    assert_eq!(bare.lines().count(), text.lines().count());
    assert_eq!(bare.len(), text.len());
    assert!(!bare.contains('x') && !bare.contains(" d"), "{bare}");
    assert!(bare.contains("$b # c") && bare.contains("${e}"), "{bare}");
}

#[test]
fn two_forms_in_one_script_are_each_named_once() {
    let note = sh("#!/bin/sh\nfor ((i=0;i<2;i++)); do\n  [[ -n $1 ]] && [[ -n $2 ]]\ndone\n");
    assert!(note.contains("- line 3: `[[ ]]` is bash"), "{note}");
    assert!(note.contains("- line 2: `(( ))` and `for ((...))` are bash"), "{note}");
    assert_eq!(note.matches("- line").count(), 2, "{note}");
}
