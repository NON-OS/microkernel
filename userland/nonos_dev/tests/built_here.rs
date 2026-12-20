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

//! Which languages this machine builds, as `nonos dev new` tells a person
//! before they write a line: exactly those with a run (`script`), Rust
//! alone today, as the user guide says; and the line names the language.

use nonos_dev::{built_here, not_built_here, script, Language};

const GUIDE: &str = include_str!("../../../docs/using/build-an-app.md");

#[test]
fn new_says_a_language_is_not_built_exactly_when_build_would() {
    for lang in [Language::Rust, Language::C, Language::Go, Language::Python] {
        assert_eq!(built_here(lang), script(lang, "hello").is_some(), "{}", lang.word());
        if !built_here(lang) {
            assert!(not_built_here(lang).starts_with(&format!("a {} app ", lang.word())));
        }
    }
    assert!(built_here(Language::Rust));
    assert!(GUIDE.contains("only a Rust app is built on the machine"));
}
