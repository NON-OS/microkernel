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

//! The templates `nonos dev new` copies (`templates/`), as the image carries
//! them: the path of each file in the folder of the app, and its text, with
//! PLACEHOLDER where the name of the app goes. A README in a template folder
//! explains the template here and is not copied into an app.

use crate::Language;

/// The files of one template: the path in the app folder, and the text.
pub type Files = &'static [(&'static str, &'static str)];

/// What each template writes where the name of the app goes.
pub const PLACEHOLDER: &str = "app-name";

// Each file named whole, not put together by concat!, so the path is a
// literal tools/nix/inputs.py finds and the build of a capsule is given it.
macro_rules! file {
    ($path:literal, $from:literal) => {
        ($path, include_str!($from))
    };
}

const RUST: Files = &[
    file!(".cargo/config.toml", "../templates/rust/cargo-config.toml"),
    file!("app.manifest", "../templates/rust/app.manifest"),
    file!("Cargo.toml", "../templates/rust/Cargo.toml"),
    file!("src/main.rs", "../templates/rust/src/main.rs"),
];
const C: Files = &[
    file!("app.manifest", "../templates/c/app.manifest"),
    file!("main.c", "../templates/c/main.c"),
];
const GO: Files = &[
    file!("app.manifest", "../templates/go/app.manifest"),
    file!("go.mod", "../templates/go/go.mod"),
    file!("main.go", "../templates/go/main.go"),
];
const PYTHON: Files = &[
    file!("app.manifest", "../templates/python/app.manifest"),
    file!("main.py", "../templates/python/main.py"),
];

/// The template of `language`, its text as the tree holds it.
pub fn template(language: Language) -> Files {
    match language {
        Language::Rust => RUST,
        Language::C => C,
        Language::Go => GO,
        Language::Python => PYTHON,
    }
}
