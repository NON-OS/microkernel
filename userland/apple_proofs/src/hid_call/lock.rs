// NONOS Operating System (AGPL-3.0-or-later)
//! The static relay of src/arch/aarch64/apple/mtp/run.rs, one to a test
//! thread. Taking it twice panics, where the spin lock of the kernel would
//! never return.

use std::cell::{RefCell, RefMut};

use crate::apple::hid_relay::Relay;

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
