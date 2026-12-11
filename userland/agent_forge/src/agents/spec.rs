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
//! What the spec writer is told: the prompt of the user. It answers with the
//! the specification of the project, exact enough to code against, and one file of
//! acceptance tests that will be sealed once the user approves them. A
//! suite the forge refuses goes back with the reason, as the exchange it was.

use super::lang::Lang;
use crate::engine::Message;

const RULES: &str = "You are a specification writer. From the request of the user, write two files. \
SPEC.md: a short, exact specification: the Python module or package under src/ to create, every \
function or class with its parameters and return value, the errors it raises, and for a command \
line tool its usage, exact output and exit codes. tests/sealed/test_<name>.py: pytest tests of \
exactly that specification, three to eight of them, deterministic, offline, writing files only \
under pytest's tmp_path, importing the code by module name. Answer only with the two files as:\n\
FILE: SPEC.md\n```\n<the specification>\n```\nFILE: tests/sealed/test_<name>.py\n```\n<the tests>\n```";

const SHELL: &str = "You are a specification writer. From the request of the owner, write two \
files. SPEC.md: a short, exact specification: the shell script src/<name>.sh to create, run as sh \
src/<name>.sh by a strict POSIX shell, its arguments and standard input, its exact output and its \
exit codes. tests/sealed/test_<name>.sh: a POSIX sh script of three to eight checks of exactly \
that specification, run from the project folder, each comparing what sh src/<name>.sh prints, or \
its exit status, with the exact expected value; deterministic, offline, with no bash forms \
(printf, never echo -e), writing files only in a folder made with mktemp -d; it prints FAIL and \
the name of each check that does not hold, and ends with exit 1 if any check did not hold and \
exit 0 otherwise. Answer only with the two files as:\n\
FILE: SPEC.md\n```\n<the specification>\n```\nFILE: tests/sealed/test_<name>.sh\n```\n<the tests>\n```";

const NODE: &str = "You are a specification writer. From the request of the owner, write two \
files. SPEC.md: a short, exact specification: the CommonJS module src/<name>.js to create, with no \
dependencies, every function or class it exports with its parameters and return value, and the \
errors it throws. tests/sealed/test_<name>.js: tests of exactly that specification written with \
node:test and node:assert/strict, three to eight of them, deterministic, offline, loading the \
code with require('../../src/<name>.js'). Answer only with the two files as:\n\
FILE: SPEC.md\n```\n<the specification>\n```\nFILE: tests/sealed/test_<name>.js\n```\n<the tests>\n```";

pub fn spec_writer(prompt: &str, lang: Lang, refused: Option<(&str, &str)>) -> Vec<Message> {
    let rules = match lang {
        Lang::Python => RULES,
        Lang::Shell => SHELL,
        Lang::Node => NODE,
    };
    let mut out =
        vec![Message::system(rules), Message::user(format!("The owner asks for: {prompt}"))];
    if let Some((answer, why)) = refused {
        out.push(Message::assistant(answer));
        out.push(Message::user(format!(
            "Those files were refused: {why}. Write both files again."
        )));
    }
    out
}
