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

//! A folder `nonos dev build` left, with a receipt naming the program, the
//! recipe and the trailer given, and what `nonos dev prove` says of it.

use nonos_dev_release_check::{proven, Out};
use nonos_hash::sha256;
use nonos_receipt::{build_shape, BuildValues};

use super::{app_with, App, MANIFEST, PROGRAM};

/// The template manifest naming `name`.
pub fn text(name: &str) -> Vec<u8> {
    String::from_utf8(MANIFEST.to_vec()).unwrap().replace("app-name", name).into_bytes()
}

/// PROGRAM built, its receipt naming the program `elf`, `recipe`, and the
/// build's own trailer or `trailer`.
pub fn built_naming(elf: &[u8], recipe: [u8; 32], trailer: Option<[u8; 32]>) -> App {
    app_with(PROGRAM, |t| {
        let v = BuildValues {
            elf_digest: *blake3::hash(elf).as_bytes(),
            tree_hash: [2; 32],
            recipe_digest: recipe,
            trailer_digest: trailer.unwrap_or_else(|| sha256(t)),
        };
        build_shape(&v).encode().unwrap()
    })
}

/// PROGRAM built with `recipe`, as its build wrote it.
pub fn built(recipe: [u8; 32]) -> App {
    built_naming(PROGRAM, recipe, None)
}

/// What `nonos dev prove hello` says of `a`, with `recipe` as its recipe file.
pub fn say(a: &App, recipe: &[u8]) -> Result<Vec<String>, String> {
    let out = Out {
        program: &a.program,
        recipe,
        trailer: &a.trailer,
        root: &a.root,
        receipt: &a.receipt,
    };
    proven("hello", &text("hello"), &out)
}
