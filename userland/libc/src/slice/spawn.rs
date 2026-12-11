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
//! Starting a signed program from slices. The request the kernel reads
//! holds each slice address and length, built here from the borrows, so
//! no caller names memory it does not hold.

use super::super::syscall::{call_raw, N_MK_CAPSULE_LOAD, N_MK_PROC_SPAWN};

const EINVAL: i64 = -22;

/// The four files of a signed program, as read from the store.
#[derive(Clone, Copy)]
pub struct Signed<'a> {
    pub elf: &'a [u8],
    pub cert: &'a [u8],
    pub manifest: &'a [u8],
    pub trailer: &'a [u8],
}

/// The wire layout `MkProcSpawn` and `MkCapsuleLoad` both read: libc
/// ProcSpawnRequest and CapsuleLoadRequest, whose field offsets
/// proc_spawn.rs and capsule_load.rs assert equal to this.
#[repr(C)]
pub struct Request {
    pub ptrs: [u64; 4],
    pub requested_caps: u64,
    pub args_ptr: u64,
    pub lens: [u32; 4],
    pub args_len: u32,
    pub last: u32,
}

/// An empty slice goes as address 0, as the requests built by hand did.
fn addr(s: &[u8]) -> u64 {
    if s.is_empty() {
        0
    } else {
        s.as_ptr() as u64
    }
}

fn len(s: &[u8]) -> Option<u32> {
    u32::try_from(s.len()).ok()
}

pub(super) fn request(p: &Signed<'_>, caps: u64, args: &[u8], last: u32) -> Option<Request> {
    let files = [p.elf, p.cert, p.manifest, p.trailer];
    Some(Request {
        ptrs: files.map(addr),
        requested_caps: caps,
        args_ptr: addr(args),
        lens: [len(p.elf)?, len(p.cert)?, len(p.manifest)?, len(p.trailer)?],
        args_len: len(args)?,
        last,
    })
}

pub(super) fn send(num: i64, req: &Request) -> i64 {
    // SAFETY: the kernel reads `req`, held for the call, and from it each
    // slice of the program and `args`, whose addresses and lengths `request`
    // took from borrows that outlive the call.
    unsafe { call_raw(num, [req as *const Request as u64, 0, 0, 0, 0, 0]) }
}

/// Start `program` as the child of this process with `caps` and the start blob
/// `args`, its stdout route in bits 0-1 of `stdio` and its stdin route in
/// bits 4-5 (the kernel process::stdio_route; 0 for neither): the child
/// pid, or the errno `mk_proc_spawn` gives. A file past `u32::MAX` bytes is
/// refused.
pub fn proc_spawn(program: &Signed<'_>, caps: u64, args: &[u8], stdio: u32) -> i64 {
    match request(program, caps, args, stdio) {
        Some(req) => send(N_MK_PROC_SPAWN, &req),
        None => EINVAL,
    }
}

/// Load `program` through the verified spawn path, attributed to
/// `on_behalf_of` when the caller may name one (0 for none).
pub fn capsule_load(program: &Signed<'_>, caps: u64, args: &[u8], on_behalf_of: u32) -> i64 {
    match request(program, caps, args, on_behalf_of) {
        Some(req) => send(N_MK_CAPSULE_LOAD, &req),
        None => EINVAL,
    }
}
