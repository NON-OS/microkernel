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

//! The forms of bash a strict POSIX sh refuses or reads as something else,
//! each with how to find it on a line of bare code (`posix::bare`) and what
//! to write in its place.

use super::posix_match as m;

pub struct Rule {
    /// Whether a line of bare code holds the form.
    pub found: fn(&str) -> bool,
    /// What the next attempt is told: the form, and the POSIX way.
    pub instead: &'static str,
}

pub static RULES: [Rule; 18] = [
    Rule {
        found: |l| l.contains("[[ "),
        instead: "`[[ ]]` is bash. Use `[ ]`: `[ \"$a\" = \"$b\" ]` for strings, \
                  `[ \"$n\" -lt 5 ]` for numbers, and `case \"$s\" in a*) ... ;; esac` \
                  to match a pattern.",
    },
    Rule {
        found: m::arith_command,
        instead: "`(( ))` and `for ((...))` are bash; only `$(( ))` is POSIX. Count with \
                  `i=0; while [ \"$i\" -lt \"$n\" ]; do ...; i=$((i + 1)); done`.",
    },
    Rule {
        found: |l| m::expansion(l, |rest| rest.starts_with(':') && !m::default_form(rest)),
        instead: "`${var:offset:length}` is bash. Take characters with \
                  `printf '%s' \"$var\" | cut -c 2-4`, or walk a string in awk with \
                  `substr(s, i, 1)`.",
    },
    Rule {
        found: m::array,
        instead: "arrays are bash. Keep a list in the positional parameters \
                  (`set -- a b c`, then `for x in \"$@\"`), or one item per line in a variable.",
    },
    Rule {
        found: |l| l.contains("<<<"),
        instead: "`<<<` is bash. Write `printf '%s\\n' \"$var\" | command`.",
    },
    Rule {
        found: |l| m::flag(l, "read", |f| f.chars().any(|c| c != 'r')),
        instead: "POSIX `read` takes only `-r` (no -n, -a, -p, -d, -t). To take a string one \
                  character at a time, walk it in awk with `substr(s, i, 1)`; to prompt, \
                  `printf` first.",
    },
    Rule {
        found: |l| m::starts(l, "function "),
        instead: "`function name` is bash. Define it as `name() { ...; }`.",
    },
    Rule {
        found: |l| m::flag(l, "echo", |f| f.contains('e') && f.chars().all(|c| "neE".contains(c))),
        instead: "`echo -e` prints the `-e` itself in a POSIX sh. Use `printf 'a\\nb\\n'`.",
    },
    Rule {
        found: |l| m::words(l).any(|w| w == "==") && m::words(l).any(|w| w == "[" || w == "test"),
        instead: "`==` in `[ ]` is bash. Compare strings with a single `=`.",
    },
    Rule { found: |l| l.contains("&>"), instead: "`&>` is bash. Write `> file 2>&1`." },
    Rule {
        found: |l| m::expansion(l, |rest| rest.starts_with(['^', ','])),
        instead: "`${var^^}` and `${var,,}` are bash. Use \
                  `printf '%s' \"$var\" | tr '[:lower:]' '[:upper:]'`.",
    },
    Rule {
        found: |l| m::expansion(l, |rest| rest.starts_with('/')),
        instead: "`${var/a/b}` is bash. Use `printf '%s' \"$var\" | sed 's/a/b/g'`.",
    },
    Rule {
        found: m::brace_range,
        instead: "`{1..5}` is bash. Count with a `while` loop and `i=$((i + 1))`.",
    },
    Rule { found: |l| m::starts(l, "source "), instead: "`source` is bash. Use `. ./file`." },
    Rule {
        found: |l| ["declare ", "typeset ", "let "].iter().any(|k| m::starts(l, k)),
        instead: "`declare`, `typeset` and `let` are bash. Assign with `name=value` and \
                  compute with `$(( ))`.",
    },
    Rule {
        found: |l| l.contains("$'"),
        instead: "`$'...'` is bash. Let `printf` make a tab or a newline: `printf 'a\\tb\\n'`.",
    },
    Rule {
        found: m::lossy_read_loop,
        instead: "this `while read` loop can lose input: it does not run for a last line \
                  with no newline at its end, `read` without `-r` drops backslashes, and \
                  without `IFS=` it trims the spaces at both ends. The loop that keeps every \
                  line whole is `while IFS= read -r line || [ -n \"$line\" ]; do ...; done`.",
    },
    Rule {
        found: m::echo_of_variable,
        instead: "`echo \"$var\"` can change the text: a POSIX `echo` reads a backslash in \
                  it as an escape, and an empty variable still prints a newline. Print a \
                  variable as it is with `printf '%s\\n' \"$var\"`.",
    },
];
