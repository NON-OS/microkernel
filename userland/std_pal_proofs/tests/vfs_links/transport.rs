// NONOS Operating System (AGPL-3.0-or-later)
//! The transport of the std fs layer with the IPC call replaced by the link
//! handlers of server.rs over a store of this thread: the path body and the
//! errno mapping are the shipped files, so a refusal reaches the caller as
//! it would through the vfs.

use std::cell::{Cell, RefCell};
use std::io;

#[path = "../../../../toolchain/nonos-std/sys/fs/nonos/transport/err.rs"]
mod err;
#[path = "../../../../toolchain/nonos-std/sys/fs/nonos/transport/path.rs"]
mod path;

pub(crate) use path::path_body;

pub const BODY_OFF: usize = 24;
pub const OP_SYMLINK: u16 = 31;
pub const OP_READLINK: u16 = 32;
const STATUS_OFF: usize = 20;

thread_local! {
    static PID: Cell<u32> = const { Cell::new(31) };
    static STORE: RefCell<crate::store::Store> = RefCell::new(crate::store::Store::seeded());
    static CALLS: RefCell<Vec<(u16, Vec<u8>)>> = const { RefCell::new(Vec::new()) };
    static FORGED: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

/// Speak as process `pid` from here on.
pub fn become_pid(pid: u32) {
    PID.with(|p| p.set(pid));
}

/// Every request made so far, op and body.
pub fn calls() -> Vec<(u16, Vec<u8>)> {
    CALLS.with(|c| c.borrow().clone())
}

/// Answer the next request with `body` and status 0, whatever it asked.
pub fn forge(body: &[u8]) {
    FORGED.with(|f| *f.borrow_mut() = Some(body.to_vec()));
}

pub fn getpid() -> u32 {
    PID.with(Cell::get)
}

pub fn vfs_port() -> io::Result<u32> {
    Ok(7)
}

pub fn call(port: u32, op: u16, body: &[u8], cap: usize) -> io::Result<Vec<u8>> {
    assert_eq!(port, 7);
    CALLS.with(|c| c.borrow_mut().push((op, body.to_vec())));
    let req = crate::protocol::Request { flags: 0, request_id: 0, payload: body };
    let mut reply = match FORGED.with(|f| f.borrow_mut().take()) {
        Some(forged) => crate::protocol::encode_response(op, 0, 0, 0, &forged),
        None => STORE.with(|s| {
            let store = &mut s.borrow_mut();
            // The process std runs in here is held to no root, one answer a
            // request as dispatch holds it.
            let ask = || crate::store::CallerRoot::Unrooted;
            let one = crate::store::OneRoot::new(&ask);
            let root = || one.get().clone();
            match op {
                OP_SYMLINK => crate::server::handlers::symlink(store, req, getpid(), root),
                OP_READLINK => crate::server::handlers::readlink(store, req, getpid(), root),
                _ => panic!("op {op} is no link op"),
            }
        }),
    };
    let status = i32::from_le_bytes(reply[STATUS_OFF..BODY_OFF].try_into().unwrap());
    if status != 0 {
        return Err(err::vfs_err(status));
    }
    reply.truncate(BODY_OFF + cap);
    Ok(reply)
}
