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
//! sources as one archive (sources.rs). jobs/dev_build.rs starts the run;
//! built.rs keeps what it wrote.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_dev::{local_tag, script, Recipe};

use super::super::fs::abspath;
use super::built::Built;
use crate::jobs::After;
use crate::term::state::State;

/// What the job runs and what takes the program after.
pub struct Plan {
    pub archive: Vec<u8>,
    pub script: String,
    pub after: Box<dyn After>,
}

/// The plan, or None with the reason on the screen.
pub fn plan(state: &mut State, args: &[&[u8]]) -> Option<Plan> {
    match prepare(state, args) {
        Ok(plan) => Some(plan),
        Err(line) => {
            state.scrollback.push_error(line.as_bytes());
            None
        }
    }
}

fn prepare(state: &mut State, args: &[&[u8]]) -> Result<Plan, String> {
    let [name] = args else { return Err("usage: nonos dev build NAME".into()) };
    let name = core::str::from_utf8(name).unwrap_or("");
    let manifest = super::app::manifest(state, "build", name)?;
    let ceiling = local_tag(&manifest).map_err(|past| {
        let past = past.join(", ");
        alloc::format!("nonos dev build: {name} asks for {past}, which this machine alone cannot tag; that needs a developer root")
    })?;
    let lang = manifest.language;
    let (Some(run), Ok(recipe)) = (script(lang, name), Recipe::for_language(lang, name).digest())
    else {
        let lang = lang.word();
        return Err(alloc::format!(
            "nonos dev build: a {lang} app is not built on this machine yet; a rust one is"
        ));
    };
    let (archive, tree) = super::sources::archive(state, name)?;
    let dir = abspath(state, name.as_bytes());
    let required = manifest.required;
    Ok(Plan {
        archive,
        script: run,
        after: Box::new(Built { dir, name: name.into(), required, ceiling, recipe, tree }),
    })
}
