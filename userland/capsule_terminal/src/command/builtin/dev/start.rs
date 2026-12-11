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

use alloc::string::String;
use alloc::vec::Vec;

use nonos_dev::{layout, run_refused, start_blob, ARGV_MAX};
use nonos_libc::{mk_proc_spawn, ProcSpawnRequest};

use super::super::fs::abspath;
use super::app::{file, manifest, PROGRAM_MAX};
use crate::term::state::State;

/// The child stdout a pipe this Terminal reads, stderr with it, stdin a
/// pipe it feeds (the kernel process::stdio_route).
const ROUTE: u32 = 1;

/// The local build pid, or the line saying why it was not started.
pub fn start(state: &mut State, args: &[&[u8]]) -> Result<u32, String> {
    let Some((name, rest)) =
        args.split_first().map(|(n, r)| (core::str::from_utf8(n).unwrap_or(""), r))
    else {
        return Err(String::from("usage: nonos dev run NAME [ARGS...]"));
    };
    let caps = manifest(state, "run", name)?.required;
    let rebuild = |why: String| alloc::format!("{why}; run nonos dev build {name}");
    let elf = file(state, "run", name, &layout::program(name), PROGRAM_MAX).map_err(rebuild)?;
    let tag =
        file(state, "run", name, &layout::start_tag(name), ARGV_MAX as u32).map_err(rebuild)?;
    let root = abspath(state, name.as_bytes());
    let words: Vec<&[u8]> = core::iter::once(name.as_bytes()).chain(rest.iter().copied()).collect();
    let Some(blob) = start_blob(&root, &words) else {
        return Err(String::from(
            "nonos dev run: the arguments pass what a program is given (4096 bytes)",
        ));
    };
    let req = ProcSpawnRequest {
        elf_ptr: elf.as_ptr() as u64,
        cert_ptr: 0,
        manifest_ptr: root.as_ptr() as u64,
        trailer_ptr: tag.as_ptr() as u64,
        requested_caps: caps,
        args_ptr: blob.as_ptr() as u64,
        elf_len: elf.len() as u32,
        cert_len: 0,
        manifest_len: root.len() as u32,
        trailer_len: tag.len() as u32,
        args_len: blob.len() as u32,
        reserved: ROUTE,
    };
    match mk_proc_spawn(&req) {
        pid if pid > 0 => Ok(pid as u32),
        rc => Err(run_refused(name, rc)),
    }
}
