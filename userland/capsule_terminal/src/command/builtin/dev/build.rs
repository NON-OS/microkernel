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
//! `nonos dev build NAME`: what the job that builds the app in folder NAME
//! needs before it starts. The Terminal reads the manifest and the sources
//! (sources.rs); nonos_dev::check_build decides the rest, the same way a host
//! check of the folder does. jobs/dev_build.rs starts the run; built.rs keeps
//! what it wrote.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_dev::{check_build, MAX_MANIFEST};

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
    let text = super::app::file(state, "build", name, "app.manifest", MAX_MANIFEST as u32)?;
    let files = super::sources::sources(state, name)?;
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(p, b)| (p.as_str(), b.as_slice())).collect();
    let c = check_build(name, &text, &refs)?;
    let dir = abspath(state, name.as_bytes());
    let (required, ceiling, recipe, tree) = (c.manifest.required, c.ceiling, c.recipe, c.tree);
    Ok(Plan {
        archive: c.archive,
        script: c.script,
        after: Box::new(Built { dir, name: name.into(), required, ceiling, recipe, tree }),
    })
}
