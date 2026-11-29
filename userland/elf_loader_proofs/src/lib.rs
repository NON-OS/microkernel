// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the kernel ELF loader and its stores into an address
//! space that is not running.
//!
//! The crate mirrors the kernel's module paths so the mounted files resolve
//! `crate::...` as they do in the kernel. Paging, the directmap and SMP are
//! replaced by `phys`, a model of consecutive physical frames and of one
//! address space's 4 KiB leaves; everything else is the kernel's own source.
#![cfg(test)]
// The mounted kernel files carry more than these proofs call.
#![allow(dead_code, unused_imports)]

extern crate alloc;

mod arch;
mod elf;
mod elf_image;
mod memory;
mod phys;
mod smp;
mod store_tests;
