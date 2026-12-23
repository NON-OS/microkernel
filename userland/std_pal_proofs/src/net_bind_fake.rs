// NONOS Operating System (AGPL-3.0-or-later)
//! net.sockets as the port search of std (transport/ephemeral.rs) meets it:
//! each BIND answered with the status a proof chooses for its port, through
//! the status table of std, and every port asked for kept in order.

use std::cell::RefCell;
use std::io::{Error, ErrorKind, Result};

use crate::net_status::consts::OP_BIND;
use crate::net_status::status::status_error;

type Answer = Box<dyn Fn(u16) -> Option<u16>>;

thread_local! {
    static ANSWER: RefCell<Option<Answer>> = RefCell::new(None);
    static ASKED: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
}

/// Answer each BIND with the status `f` gives its port, or take it on None.
pub fn answer_binds(f: impl Fn(u16) -> Option<u16> + 'static) {
    ANSWER.with(|a| *a.borrow_mut() = Some(Box::new(f)));
    ASKED.with(|a| a.borrow_mut().clear());
}

/// The ports asked for since `answer_binds`, oldest first.
pub fn asked() -> Vec<u16> {
    ASKED.with(|a| a.borrow().clone())
}

pub fn endpoint(handle: u32, ip: [u8; 4], port: u16) -> [u8; 10] {
    let mut b = [0u8; 10];
    b[0..4].copy_from_slice(&handle.to_le_bytes());
    b[4..8].copy_from_slice(&ip);
    b[8..10].copy_from_slice(&port.to_le_bytes());
    b
}

pub fn err(msg: &'static str) -> Error {
    Error::new(ErrorKind::Other, msg)
}

pub fn sk(op: u16, body: &[u8], _cap: usize) -> Result<Vec<u8>> {
    assert_eq!(op, OP_BIND, "the search sends BIND alone");
    let port = u16::from_le_bytes([body[8], body[9]]);
    ASKED.with(|a| a.borrow_mut().push(port));
    match ANSWER.with(|a| a.borrow().as_ref().and_then(|f| f(port))) {
        Some(status) => Err(status_error(op, status)),
        None => Ok(Vec::new()),
    }
}
