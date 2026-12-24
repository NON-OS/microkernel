// NONOS Operating System (AGPL-3.0-or-later)
//! The static relay of src/arch/aarch64/apple/mtp/run.rs, one to a test
//! thread. Taking it twice panics, where the spin lock of the kernel would
//! never return.

use std::cell::{RefCell, RefMut};

use crate::apple::hid_relay::{Relay, KIND_REPORT};

pub struct PerThread;

pub static RELAY: PerThread = PerThread;

thread_local! {
    static CELL: &'static RefCell<Option<Relay>> = Box::leak(Box::default());
}

impl PerThread {
    pub fn lock(&self) -> RefMut<'static, Option<Relay>> {
        CELL.with(|c| c.borrow_mut())
    }
    pub fn is_held(&self) -> bool {
        CELL.with(|c| c.try_borrow_mut().is_err())
    }
}

thread_local! {
    static SENT: RefCell<Vec<Vec<u8>>> = RefCell::default();
}

/// MTP sends `report` before the next read.
pub fn send(report: &[u8]) {
    SENT.with(|s| s.borrow_mut().push(report.to_vec()));
}

/// The step of MTP (src/arch/aarch64/apple/mtp/service.rs): what it sent since
/// goes into the relay.
pub fn step() {
    let mut relay = RELAY.lock();
    for report in SENT.with(|s| s.take()) {
        if let Some(r) = relay.as_mut() {
            r.push(KIND_REPORT, 2, &report);
        }
    }
}
