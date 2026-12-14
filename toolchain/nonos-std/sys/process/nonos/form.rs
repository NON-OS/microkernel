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

//! The form MkProcSpawn is asked in for a program with no certificate, and
//! the one request it is asked with (adr/0006-clang-lld-image-bound-plan-side-child.md).
//! A rooted process is refused every form but the tool form
//! (src/security/local_build/start_rule.rs), so it asks that one. Rooted is
//! MkFileRoot of this process with an empty buffer: 0 is not rooted, ERANGE
//! is rooted, and any other answer is the errno of the start, with no
//! request made. MkFileRoot needs IPC, so a process without it asks nothing
//! and is not rooted. Not rooted, a holder of LocalSign asks the local
//! form, any other the copy form. `send` makes the request of a program
//! read in its form. The host proofs run both on a fake kernel
//! (userland/std_pal_proofs).

use super::calls::{errno, trap, SpawnRequest, N_MK_PROC_SPAWN};
use super::program::Program;
use super::refusal;
use crate::io;

/// The bit of the reserved word that selects the tool form, beside the
/// stdio routes (src/syscall/microkernel/proc_spawn/form.rs TOOL_FORM).
pub(crate) const TOOL_FORM: u32 = 1 << 9;

const EIO: i64 = -5;
const ERANGE: i64 = -34;

/// The forms of a program with no certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// From a rooted process: the image, the root of the child in the
    /// manifest field, the local ceiling held as caps, and `TOOL_FORM`.
    Tool,
    /// From a holder of LocalSign: the tag of MkLocalSign as the trailer.
    Local,
    /// Any other: started only as the program of this process.
    Copy,
}

/// The form of a program with no certificate. `holds_ipc` is MkCapCheck of
/// IPC; `file_root` is MkFileRoot of this process with an empty buffer;
/// `holds_local_sign` is MkCapCheck of LocalSign. A refusal is the
/// negative errno MkFileRoot answered.
pub(crate) fn unsigned(
    holds_ipc: impl FnOnce() -> bool,
    file_root: impl FnOnce() -> i64,
    holds_local_sign: impl FnOnce() -> bool,
) -> Result<Form, i64> {
    if holds_ipc() {
        match file_root() {
            0 => {}
            ERANGE => return Ok(Form::Tool),
            rc if rc < 0 => return Err(rc),
            // No root fits an empty buffer: an answer past it is no answer.
            _ => return Err(EIO),
        }
    }
    Ok(if holds_local_sign() { Form::Local } else { Form::Copy })
}

/// The reserved word: the routes, and `TOOL_FORM` for the tool form.
pub(crate) fn word(routes: u32, tool: bool) -> u32 {
    if tool {
        routes | TOOL_FORM
    } else {
        routes
    }
}

/// MkProcSpawn asked once with `word`: the pid, or the negative errno as
/// the kernel answered it. Nothing is asked again after a refusal, as a
/// request without the routes would clear `TOOL_FORM` too.
pub(crate) fn ask(word: u32, spawn: impl FnOnce(u32) -> i64) -> Result<u32, i64> {
    let rc = spawn(word);
    if rc < 0 {
        return Err(rc);
    }
    u32::try_from(rc).map_err(|_| EIO)
}

/// MkProcSpawn asked once for `p`, with the start blob `args` and the stdio
/// routes `route`, `TOOL_FORM` beside them for the tool form: the pid, or
/// the error of the errno the kernel answered, in the words of refusal.rs.
pub(super) fn send(p: &Program, args: &[u8], route: u32) -> io::Result<u32> {
    let mut req = SpawnRequest {
        elf_ptr: p.elf.as_ptr() as u64,
        cert_ptr: p.cert.as_ptr() as u64,
        manifest_ptr: p.manifest.as_ptr() as u64,
        trailer_ptr: p.trailer.as_ptr() as u64,
        requested_caps: p.requested,
        args_ptr: args.as_ptr() as u64,
        elf_len: p.elf.len() as u32,
        cert_len: p.cert.len() as u32,
        manifest_len: p.manifest.len() as u32,
        trailer_len: p.trailer.len() as u32,
        args_len: args.len() as u32,
        reserved: 0,
    };
    ask(word(route, p.tool), |word| {
        req.reserved = word;
        trap(N_MK_PROC_SPAWN, &req as *const SpawnRequest as u64, 0, 0)
    })
    .map_err(|rc| errno(rc, refusal::reason(rc)))
}
