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

//! The one MkProcSpawn request of a program read in its form (form.rs).
//! Every length is measured before anything is asked, as the C library
//! reads the files (userland/nonos_musl/overlay/src/nonos/spawn_form.c
//! read_all): a part past 32 bits is E2BIG, never sent cut short, and an
//! empty image is ENOEXEC, in every form. The host proofs run both on a
//! fake kernel (userland/std_pal_proofs).

use super::calls::{errno, trap, SpawnRequest, N_MK_PROC_SPAWN};
use super::form::{ask, word};
use super::program::Program;
use super::refusal;
use crate::io;

const E2BIG: i64 = -7;
pub(super) const ENOEXEC: i64 = -8;

/// The lengths of the image, certificate, manifest, trailer and start blob
/// as the request carries them, or the negative errno, E2BIG before
/// ENOEXEC.
pub(crate) fn lengths(parts: [usize; 5]) -> Result<[u32; 5], i64> {
    let mut out = [0; 5];
    for (len, part) in out.iter_mut().zip(parts) {
        *len = u32::try_from(part).map_err(|_| E2BIG)?;
    }
    if out[0] == 0 {
        return Err(ENOEXEC);
    }
    Ok(out)
}

/// The line for an errno of `lengths`, as no request was made.
pub(crate) fn unsent(rc: i64) -> &'static str {
    if rc == E2BIG {
        "a file of the program or its start blob is past 4 GiB"
    } else {
        "the image of the program is empty"
    }
}

/// MkProcSpawn asked once for `p`, with the start blob `args` and the stdio
/// routes `route`, `TOOL_FORM` beside them for the tool form: the pid, or
/// the error of the errno the kernel answered, in the words of refusal.rs.
pub(super) fn send(p: &Program, args: &[u8], route: u32) -> io::Result<u32> {
    let parts = [p.elf.len(), p.cert.len(), p.manifest.len(), p.trailer.len(), args.len()];
    let [elf_len, cert_len, manifest_len, trailer_len, args_len] =
        lengths(parts).map_err(|rc| errno(rc, unsent(rc)))?;
    let mut req = SpawnRequest {
        elf_ptr: p.elf.as_ptr() as u64,
        cert_ptr: p.cert.as_ptr() as u64,
        manifest_ptr: p.manifest.as_ptr() as u64,
        trailer_ptr: p.trailer.as_ptr() as u64,
        requested_caps: p.requested,
        args_ptr: args.as_ptr() as u64,
        elf_len,
        cert_len,
        manifest_len,
        trailer_len,
        args_len,
        reserved: 0,
    };
    ask(word(route, p.tool), |word| {
        req.reserved = word;
        trap(N_MK_PROC_SPAWN, &req as *const SpawnRequest as u64, 0, 0)
    })
    .map_err(|rc| errno(rc, refusal::reason(rc)))
}
