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

//! The templates `nonos dev new` copies (userland/nonos_dev/templates), as
//! the image carries them: the path of each file in the folder of the app, and its
//! text, with `app-name` where the name of the app goes.

use nonos_dev::Language;

type Files = &'static [(&'static str, &'static str)];

macro_rules! file {
    ($lang:literal, $path:literal) => {
        ($path, include_str!(concat!("../../../../../nonos_dev/templates/", $lang, "/", $path)))
    };
}

const RUST: Files =
    &[file!("rust", "app.manifest"), file!("rust", "Cargo.toml"), file!("rust", "src/main.rs")];
const C: Files = &[file!("c", "app.manifest"), file!("c", "main.c")];
const GO: Files = &[file!("go", "app.manifest"), file!("go", "go.mod"), file!("go", "main.go")];
const PYTHON: Files = &[file!("python", "app.manifest"), file!("python", "main.py")];

/// The placeholder each template writes where the name of the app goes.
pub(super) const PLACEHOLDER: &str = "app-name";

pub(super) fn files(language: Language) -> Files {
    match language {
        Language::Rust => RUST,
        Language::C => C,
        Language::Go => GO,
        Language::Python => PYTHON,
    }
}
