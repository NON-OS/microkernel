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

//! Everything `nonos dev build` decides before its run starts, from the
//! bytes of the app folder alone: the manifest read, held to what this
//! machine can tag, its language one this machine builds, and the sources
//! within what a build is given and named as an archive can carry. Each
//! refusal is the line the Terminal prints. The Terminal reads the folder
//! and calls this; a host check of a folder calls the same, so the two
//! cannot say different things about one app.

use alloc::string::String;
use alloc::vec::Vec;

use crate::{local_tag, not_built_here, over, parse, script, tar, Manifest, Recipe, Refused};
use crate::{SOURCES_MAX, TREE_DOMAIN};

/// What a build of the app will run and record.
pub struct Checked {
    pub manifest: Manifest,
    /// The bits of the ceiling tag: what it needs and may ask for.
    pub ceiling: u64,
    pub script: String,
    pub recipe: [u8; 32],
    pub archive: Vec<u8>,
    /// The tree hash of the sources, as the receipt names it.
    pub tree: [u8; 32],
}

/// The line for a manifest of `name` that does not read, after `nonos dev
/// CMD: `, as every command that reads one says it.
pub fn manifest_line(cmd: &str, name: &str, r: Refused) -> String {
    let at = if r.line == 0 { String::new() } else { alloc::format!(", line {}", r.line) };
    alloc::format!("nonos dev {cmd}: {name}/app.manifest does not read{at}: {}", r.why.says())
}

/// The line for an app in folder `name` whose manifest names `named`: the
/// program, its tags and its listing all go by one name, so build refuses
/// it as publish would, before anything is made.
pub fn misnamed(cmd: &str, name: &str, named: &str) -> String {
    alloc::format!("nonos dev {cmd}: {name}/app.manifest names {named}; rename one")
}

/// The line for sources of `name` past what a build is given.
pub fn too_large(name: &str) -> String {
    alloc::format!("nonos dev build: {name}/ holds more than a build is given (1 MiB)")
}

/// The build of the app in folder `name`, from its manifest text and its
/// sources by path in that folder, or the line that says why not.
pub fn check_build(name: &str, text: &[u8], sources: &[(&str, &[u8])]) -> Result<Checked, String> {
    let manifest = parse(text).map_err(|r| manifest_line("build", name, r))?;
    if manifest.name != name {
        return Err(misnamed("build", name, &manifest.name));
    }
    let ceiling = local_tag(&manifest).map_err(|past| {
        alloc::format!(
            "nonos dev build: {name} asks for {}, which this machine alone cannot tag; \
             that needs a developer root",
            past.join(", ")
        )
    })?;
    let lang = manifest.language;
    let (Some(script), Ok(recipe)) =
        (script(lang, name), Recipe::for_language(lang, name).digest())
    else {
        return Err(alloc::format!("nonos dev build: {}", not_built_here(lang)));
    };
    if sources.iter().map(|(_, b)| b.len()).sum::<usize>() > SOURCES_MAX {
        return Err(too_large(name));
    }
    let unnamed =
        || alloc::format!("nonos dev build: a file in {name}/ has a name an archive cannot carry");
    let tree = over(TREE_DOMAIN, sources).ok_or_else(unnamed)?;
    let archive = tar(sources).map_err(|_| unnamed())?;
    Ok(Checked { manifest, ceiling, script, recipe, archive, tree })
}
