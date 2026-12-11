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

//! A written Python class whose attribute hides a method of the same name
//! is named to the next attempt; other classes, comparisons and files that
//! are not Python say nothing.

use agent_forge::forge::shadows;
use agent_forge::tree::Change;

fn file(path: &str, text: &str) -> Change {
    Change { path: path.into(), before: None, after: Some(text.as_bytes().to_vec()) }
}

/// What bench8 34-iniconf wrote, cut to the class.
const INICONF: &str = "class ParseError(ValueError):\n    pass\n\nclass Config:\n    \
    def __init__(self):\n        self.sections = []\n        self.data = {}\n\n    \
    def sections(self):\n        return self.sections\n\ndef parse(text):\n    \
    config = Config()\n    return config\n";

#[test]
fn an_attribute_that_hides_a_method_is_named() {
    let note = shadows(&[file("src/iniconf/parser.py", INICONF)]);
    assert!(note.contains("In src/iniconf/parser.py, class Config sets self.sections"), "{note}");
    assert!(note.contains("hides its method sections()"));
    assert_eq!(note.matches("hides").count(), 1, "named once, though set twice is possible");
}

#[test]
fn anything_else_says_nothing() {
    let fine = "class Account:\n    def __init__(self):\n        self._history = []\n\n    \
        def history(self):\n        if self.history == None:\n            pass\n        \
        return list(self._history)\n";
    assert_eq!(shadows(&[file("src/bank.py", fine)]), "");
    // A function after the class is not that of the class.
    let after = "class A:\n    def run(self):\n        pass\n\ndef go(self):\n    self.run = 1\n";
    assert_eq!(shadows(&[file("src/a.py", after)]), "");
    assert_eq!(shadows(&[file("src/a.js", INICONF)]), "", "only Python is read");
    let removed = Change { path: "src/a.py".into(), before: Some(vec![]), after: None };
    assert_eq!(shadows(&[removed]), "");
}
