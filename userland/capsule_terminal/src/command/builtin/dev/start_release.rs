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

//! `nonos dev run NAME` of an app imported from another machine
//! (imported.rs): the files checked again, then started in the release
//! form (MkProcSpawn), the program with its v5 trailer, exactly the caps
//! its release root was enrolled with, the app folder as its file root and
//! working directory. The kernel admits it only under a root the person
//! enrolled on the strip, from the Marketplace window.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_dev::{run_refused, start_blob};
use nonos_libc::slice::spawn_release::{release_spawn, Release};

use super::super::fs::{abspath, pid};
use super::imported::checked;
use super::start::holds_spawn;
use crate::term::state::State;

const EACCES: i64 = -13;

/// The pid of the release, or the line saying why it was not started.
pub fn start(state: &mut State, name: &str, rest: &[&[u8]], route: u32) -> Result<u32, String> {
    let dir = abspath(state, name.as_bytes());
    let i = checked(pid(state), &dir, name).map_err(|s| alloc::format!("nonos dev run: {s}"))?;
    let words: Vec<&[u8]> = core::iter::once(name.as_bytes()).chain(rest.iter().copied()).collect();
    let Some(blob) = start_blob(&dir, &words) else {
        return Err(String::from(
            "nonos dev run: the arguments pass what a program is given (4096 bytes)",
        ));
    };
    let program = Release { elf: &i.program, root: &dir, trailer: &i.checked.trailer };
    if !holds_spawn() {
        return Err(run_refused(name, -1));
    }
    match release_spawn(&program, i.checked.caps, &blob, route) {
        p if p > 0 => Ok(p as u32),
        EACCES => Err(alloc::format!(
            "nonos dev run: {name} is not enrolled here; press Enter on it in the Marketplace window"
        )),
        rc => Err(run_refused(name, rc)),
    }
}
