// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the kernel ELF loader and its stores into an address
//! space that is not running.
//!
//! The crate mirrors the module paths of the kernel so the mounted files resolve
//! `crate::...` as they do in the kernel. Paging, the directmap and SMP are
//! replaced by `phys`, a model of consecutive physical frames and of one
//! the 4 KiB of address space leaves; everything else is the source of the kernel.
#![cfg(any(test, fuzzing))]
// The mounted kernel files carry more than these proofs call.
#![allow(dead_code, unused_imports)]

extern crate alloc;

mod arch;
mod elf;
mod elf_image;
mod hardware;
mod memory;
mod phys;
mod smp;
mod store_tests;

#[cfg(fuzzing)]
pub use elf::loader::core::fuzz_glue::relocate_any;
