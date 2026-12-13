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
//! A name a test imports from a written module that neither defines nor
//! imports it, defined at the top level of another written file, is named
//! with the import that joins them; a module that has it, a name defined
//! only indented, and a file that is not Python say nothing.

use agent_forge::forge::{red, Applied};
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What 31-calc wrote in its second attempt, cut short.
const INIT: &str = "from .parser import evaluate\nfrom .lexer import tokenize\n";
const LEXER: &str = "import re\n\nclass CalcError(ValueError):\n    pass\n";
const SAID: &str = "E   ImportError: cannot import name 'CalcError' from 'calc' \
                    (/tmp/wt/src/calc/__init__.py)";

fn told(changes: &[Change], report: &str) -> String {
    red(changes, &Applied::default(), "", report, None)
}

#[test]
fn the_file_that_defines_the_name_and_the_import_are_named() {
    let changes = [file("src/calc/__init__.py", INIT), file("src/calc/lexer.py", LEXER)];
    let note = "src/calc/__init__.py neither defines nor imports CalcError, so `from calc import \
                CalcError` finds none; src/calc/lexer.py defines it at line 3. Add `from .lexer \
                import CalcError` to src/calc/__init__.py.";
    let twice = format!("{SAID}\n{SAID}\n");
    let said = told(&changes, &twice);
    assert_eq!(said.matches(note).count(), 1, "{said}");
    let closed = "from .parser import (\n    evaluate,\n)\n\ndef f():\n    raise CalcError\n";
    let changes = [file("src/calc/__init__.py", closed), file("src/calc/lexer.py", LEXER)];
    assert!(told(&changes, SAID).contains(note), "an import closed is read no further");
}

#[test]
fn a_file_in_another_folder_is_imported_by_its_dotted_path() {
    let changes = [
        file("src/app/main.py", "import os\nfrom app.util import CalcErrorX\n"),
        file("src/lib/errors.py", "CalcError = ValueError\n"),
    ];
    let said = "ImportError: cannot import name 'CalcError' from 'app.main' (/w/src/app/main.py)";
    let told = told(&changes, said);
    assert!(told.contains("Add `from lib.errors import CalcError` to src/app/main.py."), "{told}");
}

#[test]
fn a_module_that_has_the_name_or_none_that_defines_it_says_nothing() {
    for init in [
        "from .parser import evaluate, CalcError\n",
        "from .parser import (\n    evaluate,\n    CalcError,\n)\n",
        "import CalcError\n",
        "CalcError = ValueError\n",
    ] {
        let changes = [file("src/calc/__init__.py", init), file("src/calc/lexer.py", LEXER)];
        assert!(!told(&changes, SAID).contains("neither defines"), "{init}");
    }
    let indented = "class Lexer:\n    class CalcError(ValueError):\n        pass\n";
    for other in [file("src/calc/lexer.py", indented), file("src/calc/lexer.txt", LEXER)] {
        let changes = [file("src/calc/__init__.py", INIT), other];
        assert!(!told(&changes, SAID).contains("neither defines"));
    }
    let gone = Change { path: "src/calc/__init__.py".into(), before: None, after: None };
    assert!(!told(&[gone, file("src/calc/lexer.py", LEXER)], SAID).contains("neither defines"));
}
