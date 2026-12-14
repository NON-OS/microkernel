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

//! spawn: the streams routed, the program read in its form, MkProcSpawn called, and the child given
//! its pipes.

use crate::ffi::{OsStr, OsString};
use crate::io;
use crate::process::StdioPipes;
use crate::sys::pal::local_spawn;

use super::calls::{errno, holds_spawn, trap, SpawnRequest, N_MK_PROC_SPAWN};
use super::command::Command;
use super::form;
use super::limits::STDERR_SHIFT;
use super::process::Process;
use super::program;
use super::refusal;
use super::spawn_attach::attach;
use super::stdio::Stdio;

impl Command {
    pub fn spawn(
        &mut self,
        default: Stdio,
        needs_stdin: bool,
    ) -> io::Result<(Process, StdioPipes)> {
        let routes = self.routes(default, needs_stdin)?;

        if !holds_spawn() {
            return Err(io::const_error!(
                io::ErrorKind::PermissionDenied,
                "this program does not hold ProcessSpawn"
            ));
        }
        let args = self.start_blob()?;
        // The program (nonos/program.rs), a bare name looked for in the PATH
        // the child will see, and its file root should it be a local build.
        let env = self.env.capture();
        let var = |name: &str| env.get(OsStr::new(name)).map(OsString::as_os_str);
        let base = program::base(&self.program, var("PATH"));
        let root = || program::file_root(var(local_spawn::FILE_ROOT_VAR), self.get_current_dir());
        let program::Program { elf, cert, manifest, trailer, requested, tool } =
            program::read(&base, root)?;
        let route = routes.out | (routes.err << STDERR_SHIFT) | routes.input;
        let mut req = SpawnRequest {
            elf_ptr: elf.as_ptr() as u64,
            cert_ptr: cert.as_ptr() as u64,
            manifest_ptr: manifest.as_ptr() as u64,
            trailer_ptr: trailer.as_ptr() as u64,
            requested_caps: requested,
            args_ptr: args.as_ptr() as u64,
            elf_len: elf.len() as u32,
            cert_len: cert.len() as u32,
            manifest_len: manifest.len() as u32,
            trailer_len: trailer.len() as u32,
            args_len: args.len() as u32,
            reserved: 0,
        };
        // Asked once, the refusal as the kernel answered it (nonos/form.rs).
        let pid = form::ask(form::word(route, tool), |word| {
            req.reserved = word;
            trap(N_MK_PROC_SPAWN, &req as *const SpawnRequest as u64, 0, 0)
        })
        .map_err(|rc| errno(rc, refusal::reason(rc)))?;
        attach(pid, routes)
    }
}
