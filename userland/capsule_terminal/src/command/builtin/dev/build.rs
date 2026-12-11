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
//! `nonos dev build NAME`: what the build of the app in the folder NAME
//! needs before it starts. Its manifest read and held to what this machine
//! alone can tag, the run for its language (nonos_dev::script), and its
//! sources, every file but out/ and target/, as one archive
//! (nonos_dev::tar). jobs/dev_build.rs starts the run; built.rs keeps what
//! it wrote.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{list_paths, read_file};
use nonos_dev::{is_source, local_tag, script, tar, Recipe, SOURCES_MAX};

use super::super::fs::{abspath, pid};
use super::built::Built;
use crate::jobs::After;
use crate::term::state::State;

/// What the job runs and what takes the program after.
pub struct Plan {
    pub archive: Vec<u8>,
    pub script: String,
    pub after: Box<dyn After>,
}

pub fn plan(state: &mut State, args: &[&[u8]]) -> Option<Plan> {
    let name = match args {
        [name] => core::str::from_utf8(name).unwrap_or(""),
        _ => return say(state, "usage: nonos dev build NAME"),
    };
    let manifest = match super::app::manifest(state, "build", name) {
        Ok(m) => m,
        Err(why) => return say(state, &why),
    };
    let ceiling = match local_tag(&manifest) {
        Ok(bits) => bits,
        Err(past) => {
            let line = alloc::format!(
                "nonos dev build: {name} asks for {}, which this machine alone cannot tag; that needs a developer root",
                past.join(", ")
            );
            return say(state, &line);
        }
    };
    let lang = manifest.language;
    let (Some(run), Ok(recipe)) = (script(lang, name), Recipe::for_language(lang, name).digest())
    else {
        let line = alloc::format!(
            "nonos dev build: a {} app is not built on this machine yet; a rust one is",
            lang.word()
        );
        return say(state, &line);
    };
    let files = match sources(state, name) {
        Ok(f) => f,
        Err(why) => return say(state, &why),
    };
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(p, b)| (p.as_str(), b.as_slice())).collect();
    let Ok(archive) = tar(&refs) else {
        return say(
            state,
            &alloc::format!(
                "nonos dev build: a file in {name}/ has a name an archive cannot carry"
            ),
        );
    };
    let dir = abspath(state, name.as_bytes());
    let after =
        Box::new(Built { dir, name: name.into(), required: manifest.required, ceiling, recipe });
    Some(Plan { archive, script: run, after })
}

/// Every source in the folder of the app, by its path there, in name order.
fn sources(state: &mut State, name: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let owner = pid(state);
    let mut prefix = abspath(state, name.as_bytes());
    prefix.push(b'/');
    let listed = list_paths(owner, &prefix)
        .map_err(|_| alloc::format!("nonos dev build: {name}/ cannot be listed"))?;
    let (mut out, mut total) = (Vec::new(), 0);
    for full in listed {
        let Some(rel) = full.strip_prefix(core::str::from_utf8(&prefix).unwrap_or("")) else {
            continue;
        };
        if rel.ends_with('/') || !is_source(rel) {
            continue;
        }
        let bytes = read_file(owner, full.as_bytes(), SOURCES_MAX as u32 + 1)
            .map_err(|_| alloc::format!("nonos dev build: {name}/{rel} cannot be read"))?;
        total += bytes.len();
        if total > SOURCES_MAX {
            return Err(alloc::format!(
                "nonos dev build: {name}/ holds more than a build is given (1 MiB)"
            ));
        }
        out.push((String::from(rel), bytes));
    }
    out.sort();
    Ok(out)
}

fn say(state: &mut State, line: &str) -> Option<Plan> {
    state.scrollback.push_error(line.as_bytes());
    None
}
