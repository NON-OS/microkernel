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

//! `MkProcSpawn` in the release form: a program built on another machine,
//! started under the release root the person enrolled for it on the strip.
//! No certificate; the file root where the manifest goes, as for a program
//! built here; the trailer is its v5 path at slot 0; and the caps must be
//! exactly the ones that root was enrolled with. The kernel measures the
//! image and folds the trailer before anything is mapped, and answers
//! EACCES alike for a root not enrolled, another slot, a trailer that does
//! not fold, and caps not equal (src/syscall/microkernel/proc_spawn).

use super::super::syscall::N_MK_PROC_SPAWN;
use super::spawn::{request, send, Signed};

const EINVAL: i64 = -22;

/// The bit of the reserved word that selects the release form; the stdio
/// routes keep bits 0 to 5 (kernel proc_spawn/request.rs).
pub const RELEASE_FORM: u32 = 1 << 8;

/// A program from another machine, as the store fetched it.
#[derive(Clone, Copy)]
pub struct Release<'a> {
    pub elf: &'a [u8],
    /// The child file root: an absolute path inside the caller own root.
    pub root: &'a [u8],
    /// Its v5 trailer at slot 0.
    pub trailer: &'a [u8],
}

/// Start `program` as this process child with exactly `caps`, the start
/// blob `args` and the stdio routes in `stdio`, as `proc_spawn` takes them:
/// the child pid, or a negative errno. `stdio` naming the form bit itself,
/// or a file past `u32::MAX` bytes, is refused with EINVAL unsent.
pub fn release_spawn(program: &Release<'_>, caps: u64, args: &[u8], stdio: u32) -> i64 {
    if stdio & RELEASE_FORM != 0 {
        return EINVAL;
    }
    let signed =
        Signed { elf: program.elf, cert: &[], manifest: program.root, trailer: program.trailer };
    match request(&signed, caps, args, stdio | RELEASE_FORM) {
        Some(req) => send(N_MK_PROC_SPAWN, &req),
        None => EINVAL,
    }
}
