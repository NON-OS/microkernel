// NONOS Operating System (AGPL-3.0-or-later)
//! The rights of the caller, as a call asks for them: each thread holds
//! StoreWrite unless a test takes it away.

use std::cell::Cell;

thread_local! {
    static STORE_WRITE: Cell<bool> = const { Cell::new(true) };
}

pub struct Caps;

impl Caps {
    pub fn can_store_write(&self) -> bool {
        STORE_WRITE.with(Cell::get)
    }
}

pub fn current_caps_or_default() -> Caps {
    Caps
}

/// Give this thread StoreWrite, or take it away.
pub fn hold_store_write(on: bool) {
    STORE_WRITE.with(|s| s.set(on));
}
