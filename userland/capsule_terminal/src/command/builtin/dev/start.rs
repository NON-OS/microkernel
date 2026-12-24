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
//! `nonos dev run NAME [ARGS...]`: the program `nonos dev build` left in
//! out/NAME, started as a local build (MkProcSpawn local form): its start
//! tag as the trailer, exactly the caps its manifest needs, the app folder
//! as its file root and working directory. Its output and input are this
//! screen (jobs/dev_run.rs). The kernel checks the tag is this machine
//! for those caps; a release Terminal holds no ProcessSpawn and is refused.
//! An app imported from another machine starts in the release form
//! (start_release.rs). What a local build's manifest says it needs and may
//! ask for is handed back with its pid, so its refusals are said in a
//! person's words once it ends (jobs/dev_refused.rs).

use alloc::string::String;
use alloc::vec::Vec;

use nonos_dev::{layout, run_refused, start_blob, ARGV_MAX};
use nonos_libc::slice::spawn::{proc_spawn, Signed};
use nonos_libc::{mk_cap_check, mk_getpid};
use nonos_shell::start_env::environment;

use super::super::fs::{abspath, pid};
use super::app::{file, manifest, PROGRAM_MAX};
use super::imported::imported;
use crate::jobs::dev_refused::DevApp;
use crate::term::state::State;

/// The child stdout a pipe this Terminal reads, stderr with it, stdin a
/// pipe it feeds (the kernel process::stdio_route).
const ROUTE: u32 = 1;

/// ProcessSpawn, as abi/caps.toml numbers it.
const PROCESS_SPAWN: u64 = 1 << 44;

/// Whether this Terminal holds ProcessSpawn. A release seal leaves it out of
/// the manifest, and a call outside the manifest ends the capsule, so it is
/// asked first (MkCapCheck is ungated).
pub(super) fn holds_spawn() -> bool {
    mk_cap_check(mk_getpid(), PROCESS_SPAWN)
}

/// The start blob of a program in `dir` with `words`, given the environment
/// this Terminal hands every start: HOME, what was exported, and the
/// assignments typed before the command (`nonos_shell::start_env`).
pub(super) fn blob(state: &State, dir: &[u8], words: &[&[u8]]) -> Result<Vec<u8>, String> {
    let env = environment(&state.vars, &state.exported, &state.start_env)
        .map_err(|why| String::from_utf8_lossy(why).into_owned())?;
    let env: Vec<&[u8]> = env.iter().map(Vec::as_slice).collect();
    start_blob(Some(dir), &env, words).ok_or_else(|| {
        String::from("nonos dev run: the arguments pass what a program is given (4096 bytes)")
    })
}

/// The local build pid, with what it was started holding, or the line saying
/// why it was not started. An imported app is started without the second.
pub fn start(state: &mut State, args: &[&[u8]]) -> Result<(u32, Option<DevApp>), String> {
    let Some((name, rest)) =
        args.split_first().map(|(n, r)| (core::str::from_utf8(n).unwrap_or(""), r))
    else {
        return Err(String::from("usage: nonos dev run NAME [ARGS...]"));
    };
    if imported(pid(state), &abspath(state, name.as_bytes()), name) {
        return super::start_release::start(state, name, rest, ROUTE).map(|pid| (pid, None));
    }
    let caps = manifest(state, "run", name)?.required;
    let rebuild = |why: String| alloc::format!("{why}; run nonos dev build {name}");
    let elf = file(state, "run", name, &layout::program(name), PROGRAM_MAX).map_err(rebuild)?;
    let tag =
        file(state, "run", name, &layout::start_tag(name), ARGV_MAX as u32).map_err(rebuild)?;
    let root = abspath(state, name.as_bytes());
    let words: Vec<&[u8]> = core::iter::once(name.as_bytes()).chain(rest.iter().copied()).collect();
    let blob = blob(state, &root, &words)?;
    // The local form: no certificate, the file root where the manifest goes,
    // the start tag where the trailer goes.
    let program = Signed { elf: &elf, cert: &[], manifest: &root, trailer: &tag };
    if !holds_spawn() {
        return Err(run_refused(name, -1));
    }
    match proc_spawn(&program, caps, &blob, ROUTE) {
        pid if pid > 0 => {
            let app = manifest(state, "run", name).ok().map(|m| started(name, &m));
            Ok((pid as u32, app))
        }
        rc => Err(run_refused(name, rc)),
    }
}

/// What `name` was started with: the capabilities its manifest needs, and
/// those it may ask for. A grant made at the console is read from no call
/// here; a refused service call's line says what was held.
fn started(name: &str, manifest: &nonos_dev::Manifest) -> DevApp {
    DevApp { name: String::from(name), held: manifest.required, optional: manifest.optional }
}
