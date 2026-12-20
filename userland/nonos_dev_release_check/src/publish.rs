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

//! What `nonos dev publish` holds a built app to before it asks the keyring
//! for anything, from the bytes of its folder: the manifest names the
//! folder, and the build left a recipe, a receipt and a root that read, and
//! a program its trailer proves. Each refusal is the line the Terminal
//! prints. The proof is checked as an importing machine checks it (fold.rs),
//! so a program changed after its build is never listed under another proof.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_dev::{built_receipt, manifest_line, misnamed, parse, recipe_of, Manifest};

use crate::proves;

/// The manifest of the app in folder `name`, which must name that folder.
pub fn publish_manifest(name: &str, text: &[u8]) -> Result<Manifest, String> {
    let manifest = parse(text).map_err(|r| manifest_line("publish", name, r))?;
    if manifest.name != name {
        return Err(misnamed("publish", name, &manifest.name));
    }
    Ok(manifest)
}

/// The files a build left under out/, as read.
pub struct Out<'a> {
    pub program: &'a [u8],
    pub recipe: &'a [u8],
    pub trailer: &'a [u8],
    pub root: &'a [u8],
    pub receipt: &'a [u8],
}

/// What a listing names of the build, read from those files.
pub struct Publishable {
    pub recipe: [u8; 32],
    pub root: [u8; 32],
    /// The receipt as the build wrote it, link 7 emptied should a publish
    /// have quoted it since.
    pub receipt: Vec<u8>,
}

/// The build of `name`, held to what a listing names of it.
pub fn publishable(name: &str, m: &Manifest, out: &Out<'_>) -> Result<Publishable, String> {
    let again = |file: &str| {
        alloc::format!("nonos dev publish: {name}/out/{file} does not read; build it again")
    };
    let recipe = recipe_of(out.recipe).ok_or_else(|| again(&alloc::format!("{name}.recipe")))?;
    let receipt =
        built_receipt(out.receipt).ok_or_else(|| again(&alloc::format!("{name}.receipt")))?;
    let root = <[u8; 32]>::try_from(out.root).map_err(|_| again(&alloc::format!("{name}.root")))?;
    if proves(out.program, m.required, &root, out.trailer).is_err() {
        return Err(alloc::format!(
            "nonos dev publish: {name}/out/{name} is not the program its trailer proves; build it again"
        ));
    }
    Ok(Publishable { recipe, root, receipt })
}
