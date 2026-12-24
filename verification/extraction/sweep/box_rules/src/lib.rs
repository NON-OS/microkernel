// NONOS Operating System (AGPL-3.0-or-later)
//! Extraction root for the folder rule of a Linux box,
//! `userland/capsule_linux/src/linux/boxed/folders.rs`: the paths a box
//! lets be written. preset.rs, items.rs and dests.rs are included because
//! folders.rs names `OWN` from preset.rs, and they name each other. `folder`
//! is not an entry point: Aeneas does not translate the `OWN` constant. The forwarding functions exist because a Charon entry point
//! names a crate-root item; they add no logic, and the refinement proves each
//! one is its function. The files sit in `boxed`, so no Rust argument named
//! `folders` shadows the module in the Lean.

extern crate alloc;

/// Named as capsule_linux names it, so `super::` in each file resolves.
#[path = "../../../../../userland/capsule_linux/src/linux/boxed"]
pub mod boxed {
    pub mod dests;
    pub mod folders;
    pub mod items;
    pub mod memory;
    pub mod preset;
}

pub fn under(path: &[u8], folder: &[u8]) -> bool {
    boxed::folders::under(path, folder)
}

pub fn may_write(held: &[alloc::vec::Vec<u8>], path: &[u8]) -> bool {
    boxed::folders::may_write(held, path)
}
