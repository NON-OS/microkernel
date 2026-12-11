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
//! An app folder as `nonos dev grant` and `nonos dev build` read it: a file
//! in it, and its manifest read as `nonos dev` holds it, each refusal said
//! as the line of the command.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::read_file;
use nonos_dev::{parse, Manifest};

use super::super::fs::{abspath, pid};
use crate::term::state::State;

/// The most a program built here may take.
pub(super) const PROGRAM_MAX: u32 = 256 << 20;

/// The file `rel` in the app folder `name`, at most `max` bytes.
pub(super) fn file(
    state: &mut State,
    cmd: &str,
    name: &str,
    rel: &str,
    max: u32,
) -> Result<Vec<u8>, String> {
    let at = abspath(state, alloc::format!("{name}/{rel}").as_bytes());
    read_file(pid(state), &at, max)
        .map_err(|_| alloc::format!("nonos dev {cmd}: {name}/{rel} cannot be read"))
}

/// The app manifest, or the line saying why it does not read.
pub(super) fn manifest(state: &mut State, cmd: &str, name: &str) -> Result<Manifest, String> {
    let text = file(state, cmd, name, "app.manifest", nonos_dev::MAX_MANIFEST as u32)?;
    parse(&text).map_err(|r| {
        let at = if r.line == 0 { String::new() } else { alloc::format!(", line {}", r.line) };
        alloc::format!("nonos dev {cmd}: {name}/app.manifest does not read{at}: {}", r.why.says())
    })
}
