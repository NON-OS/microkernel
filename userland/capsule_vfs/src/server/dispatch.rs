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

use super::handlers;
use crate::protocol::{
    encode_response, Request, EINVAL, OP_CHMOD, OP_CLOSE, OP_CLOSE_LAST, OP_COPY, OP_DIRSTAT,
    OP_GENERATION, OP_HEALTHCHECK, OP_JOURNAL_LIST, OP_JOURNAL_TOUCH, OP_LIST, OP_LOCK, OP_MKDIR,
    OP_OPEN, OP_PREAD, OP_PWRITE, OP_READ, OP_READLINK, OP_RENAME, OP_RMDIR, OP_SEARCH, OP_SEEK,
    OP_SETTIMES, OP_STAT, OP_STORE_FORGET, OP_STORE_INSTALL, OP_STORE_KEPT, OP_STORE_PERSIST,
    OP_STORE_REMOVE, OP_STORE_STATUS, OP_STORE_UNINSTALL, OP_SYMLINK, OP_TRUNCATE, OP_UNLINK,
    OP_USAGE, OP_WRITE,
};
use crate::store::{OneRoot, Store};

pub fn dispatch(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    // One kernel answer, asked at the first need: no gate, walk or handler asks again.
    let payload = req.payload;
    let ask = || super::fs_gate::request_root(payload, sender_pid);
    let root = OneRoot::new(&ask);
    // The links on its way, followed for their maker; the gates are asked
    // of it, of each link it passes and of the paths the links lead to.
    let caller = || super::handlers::split_caller(payload, sender_pid).map(|(pid, _)| pid);
    let live = super::fs_gate::Live;
    let refused = |r: &Request<'_>| super::gates::refused(r, sender_pid, &root, &live);
    let led = match super::admit::admit(store, &req, refused, caller, &root) {
        Ok(led) => led,
        Err(reply) => return reply,
    };
    let req = match &led {
        Some(payload) => Request { payload, ..req },
        None => req,
    };
    /*
     * One place, so no handler can forget. Bumped on the attempt rather than on
     * success: a refused mkdir moving the counter costs one redundant listing,
     * while a handler that forgets leaves a desktop that never updates.
     */
    if mutates(req.op) {
        super::generation::bump();
    }
    match req.op {
        OP_OPEN => handlers::open(store, req, sender_pid),
        OP_CLOSE => handlers::close(store, req, sender_pid),
        OP_CLOSE_LAST => handlers::close_last(store, req, sender_pid),
        OP_READ => handlers::read(store, req, sender_pid),
        OP_WRITE => handlers::write(store, req, sender_pid),
        OP_PREAD => handlers::pread(store, req, sender_pid),
        OP_PWRITE => handlers::pwrite(store, req, sender_pid),
        OP_STAT => handlers::stat(store, req, sender_pid),
        OP_LIST => handlers::list(store, req, sender_pid, || root.get().clone()),
        OP_MKDIR => handlers::mkdir(store, req, sender_pid, || root.get().clone()),
        OP_UNLINK => handlers::unlink(store, req, sender_pid),
        OP_RENAME => handlers::rename(store, req, sender_pid),
        OP_RMDIR => handlers::rmdir(store, req, sender_pid),
        OP_COPY => handlers::copy(store, req, sender_pid),
        OP_TRUNCATE => handlers::truncate(store, req, sender_pid),
        OP_SEEK => handlers::seek(store, req, sender_pid),
        OP_LOCK => handlers::lock(store, req, sender_pid),
        OP_STORE_PERSIST => handlers::store_persist(store, req, sender_pid),
        OP_STORE_REMOVE => handlers::store_remove(req, sender_pid),
        OP_STORE_STATUS => handlers::store_status(req),
        OP_STORE_KEPT => handlers::store_kept(store, req, sender_pid),
        OP_STORE_FORGET => handlers::store_forget(store, req, sender_pid),
        OP_STORE_INSTALL => handlers::store_install(store, req, sender_pid),
        OP_STORE_UNINSTALL => handlers::store_uninstall(store, req, sender_pid),
        OP_USAGE => handlers::usage(store, req, sender_pid),
        OP_CHMOD => handlers::chmod(store, req, sender_pid),
        OP_SETTIMES => handlers::settimes(store, req, sender_pid, || root.get().clone()),
        OP_HEALTHCHECK => handlers::healthcheck(req),
        OP_DIRSTAT => handlers::dirstat(store, req, sender_pid),
        OP_JOURNAL_TOUCH => handlers::journal_touch(store, req, sender_pid),
        OP_JOURNAL_LIST => handlers::journal_list(store, req, sender_pid),
        OP_SEARCH => handlers::search(store, req, sender_pid),
        OP_GENERATION => handlers::generation_op(req),
        OP_SYMLINK | OP_READLINK => links(store, req, sender_pid, &root),
        _ => encode_response(req.op, req.flags, req.request_id, EINVAL, &[]),
    }
}

/// Whether an op can change what a listing would return.
///
/// Reads are absent on purpose. `OP_SEEK` and `OP_OPEN` move file state that no
/// directory listing shows, so counting them would wake every watcher on a
/// read-only workload.
fn mutates(op: u16) -> bool {
    matches!(
        op,
        OP_WRITE
            | OP_PWRITE
            | OP_MKDIR
            | OP_UNLINK
            | OP_RENAME
            | OP_RMDIR
            | OP_COPY
            | OP_TRUNCATE
            | OP_CHMOD
            | OP_SETTIMES
            | OP_STORE_PERSIST
            | OP_STORE_FORGET
            | OP_STORE_REMOVE
            | OP_STORE_INSTALL
            | OP_STORE_UNINSTALL
            | OP_SYMLINK
    )
}

/// The link ops, with the one root of the request the gate held them to.
fn links(store: &mut Store, req: Request<'_>, sender_pid: u32, one: &OneRoot<'_>) -> Vec<u8> {
    let root = || one.get().clone();
    match req.op {
        OP_SYMLINK => handlers::symlink(store, req, sender_pid, root),
        OP_READLINK => handlers::readlink(store, req, sender_pid, root),
        _ => encode_response(req.op, req.flags, req.request_id, EINVAL, &[]),
    }
}
