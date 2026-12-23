// NONOS Operating System (AGPL-3.0-or-later)
//! The IPC call of std replaced by a direct call of the shipped list
//! handler over the store of store.rs, with the shipped path body and
//! errno map.

use std::cell::{Cell, RefCell};
use std::io;

use crate::store::CallerRoot::Unrooted;

#[path = "../../../../toolchain/nonos-std/sys/fs/nonos/transport/err.rs"]
mod err;
#[path = "../../../../toolchain/nonos-std/sys/fs/nonos/transport/path.rs"]
mod path;

pub(crate) use path::path_body;

pub const BODY_OFF: usize = 24;
pub const OP_LIST: u16 = 6;
// The value std sends is held to this one by the test that reads both.
pub const LIST_LINKS: u8 = crate::server::types::LIST_LINKS;
const STATUS_OFF: usize = 20;

thread_local! {
    static PID: Cell<u32> = const { Cell::new(31) };
    static STORE: RefCell<crate::store::Store> = RefCell::new(crate::store::Store::seeded());
    static SENT: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}

pub fn become_pid(pid: u32) {
    PID.with(|p| p.set(pid));
}

pub fn getpid() -> u32 {
    PID.with(Cell::get)
}

pub fn sent() -> Vec<Vec<u8>> {
    SENT.with(|s| s.borrow().clone())
}

pub fn plant_link(path: &str, maker: u32) {
    STORE.with(|s| s.borrow_mut().make_link(path, "/tmp/f", maker, &Unrooted)).expect("a link");
}

pub fn call(op: u16, body: &[u8]) -> io::Result<Vec<u8>> {
    assert_eq!(op, OP_LIST);
    SENT.with(|s| s.borrow_mut().push(body.to_vec()));
    let req = crate::protocol::Request { op, flags: 0, request_id: 0, payload: body };
    // One answer a request, as dispatch holds it.
    let ask = || Unrooted;
    let one = crate::store::OneRoot::new(&ask);
    let root = || one.get().clone();
    let reply =
        STORE.with(|s| crate::server::handlers::list(&mut s.borrow_mut(), req, getpid(), root));
    let status = reply.get(STATUS_OFF..BODY_OFF).and_then(|w| w.try_into().ok());
    match status.map(i32::from_le_bytes) {
        Some(0) => Ok(reply),
        Some(errno) => Err(err::vfs_err(errno)),
        None => Err(err::err("short reply")),
    }
}
