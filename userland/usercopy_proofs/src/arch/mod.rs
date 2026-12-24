// NONOS Operating System (AGPL-3.0-or-later)
//! What usercopy takes from `crate::arch`: the descriptor vocabulary, the
//! active root, and a masked section, which on the host is the call itself.

pub mod paging;

/// The root the model's current space installed.
pub fn active_page_table_root() -> u64 {
    crate::model::root()
}

/// One host thread is one CPU with nothing to mask.
pub fn run_without_interrupts<R, F: FnOnce() -> R>(f: F) -> R {
    f()
}
