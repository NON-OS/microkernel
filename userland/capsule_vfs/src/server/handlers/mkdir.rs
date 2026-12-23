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

use alloc::vec::Vec;
use core::str;

use nonos_libc::slice::bytes::debug_line;

use super::path::{is_read_only, normalize};
use super::util::{map_store_err, split_caller};
use crate::protocol::{
    encode_response, Request, EACCES, EINVAL, MAX_PATH_BYTES, MKDIR_PARENTS, OP_MKDIR,
};
use crate::server::fs_gate::run_start::{reclaim_line, run_start, Reclaim};
use crate::store::{CallerRoot, Store, StoreError};

// Payload: u32 caller_pid, u8 path_len, path bytes, then optionally u8
// flags. MKDIR_PARENTS makes the missing directories above the path too, as
// mkdir -p; without it the parent must be there, as mkdir(2) has it. `root`
// is the root the kernel answers for the caller (fs_gate request_root),
// asked only for the create of a tool run (fs_gate/run_start.rs).
pub fn mkdir(
    store: &mut Store,
    req: Request<'_>,
    sender_pid: u32,
    root: impl FnOnce() -> CallerRoot,
) -> Vec<u8> {
    let (pid, rest) = match split_caller(req.payload, sender_pid) {
        Ok(v) => v,
        Err(s) => return encode_response(OP_MKDIR, req.flags, req.request_id, s, &[]),
    };
    if rest.is_empty() {
        return encode_response(OP_MKDIR, req.flags, req.request_id, EINVAL, &[]);
    }
    let len = rest[0] as usize;
    if len == 0 || len > MAX_PATH_BYTES as usize || rest.len() < 1 + len {
        return encode_response(OP_MKDIR, req.flags, req.request_id, EINVAL, &[]);
    }
    let parents = match rest.get(1 + len) {
        None => false,
        Some(&f) if f & !MKDIR_PARENTS == 0 => f & MKDIR_PARENTS != 0,
        Some(_) => return encode_response(OP_MKDIR, req.flags, req.request_id, EINVAL, &[]),
    };
    let path = match str::from_utf8(&rest[1..1 + len]) {
        Ok(s) => s,
        Err(_) => return encode_response(OP_MKDIR, req.flags, req.request_id, EINVAL, &[]),
    };
    let Some(path) = normalize(path) else {
        return encode_response(OP_MKDIR, req.flags, req.request_id, EINVAL, &[]);
    };
    if is_read_only(&path) {
        return encode_response(OP_MKDIR, req.flags, req.request_id, EACCES, &[]);
    }
    let made =
        if parents { store.mkdir_all(&path, pid) } else { make_run(store, &path, pid, root) };
    match made {
        Ok(()) => encode_response(OP_MKDIR, req.flags, req.request_id, 0, &[]),
        Err(e) => encode_response(OP_MKDIR, req.flags, req.request_id, map_store_err(e), &[]),
    }
}

/// The mkdir of `path` without parents: the ended runs run_start names for
/// it go first (make_after). A root the kernel could not answer starts no
/// run and makes nothing, since only a known root may name its run.
pub fn make_run(
    store: &mut Store,
    path: &str,
    pid: u32,
    root: impl FnOnce() -> CallerRoot,
) -> Result<(), StoreError> {
    let mut unknown = false;
    let held = || match root() {
        CallerRoot::Rooted(r) => Some(r),
        CallerRoot::Unrooted | CallerRoot::Kernel => None,
        CallerRoot::Unknown => {
            unknown = true;
            None
        }
    };
    let found = run_start(path, store.exists(path), store.names(), held);
    if unknown {
        return Err(StoreError::AccessDenied);
    }
    make_after(store, path, pid, found.as_ref())
}

/// Remove every run `found` names, then make `path`. A failed removal is the
/// error of the mkdir, which then makes nothing; runs removed before it stay
/// removed.
pub fn make_after(
    store: &mut Store,
    path: &str,
    pid: u32,
    found: Option<&Reclaim>,
) -> Result<(), StoreError> {
    if let Some(found) = found {
        reclaim(store, found)?;
    }
    store.mkdir(path, pid)
}

/// Remove every run `found` names, whole, closing their descriptors and
/// zeroizing their bytes (rmdir.rs), and print one line when any went.
pub fn reclaim(store: &mut Store, found: &Reclaim) -> Result<(), StoreError> {
    for run in &found.runs {
        store.rmdir_run(run)?;
    }
    if !found.runs.is_empty() {
        let _ = debug_line(reclaim_line(found).as_ref());
    }
    Ok(())
}
