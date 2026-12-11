// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/sys/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/sys/io/mod.rs"]
pub mod io;

pub use io::{inb, inl, inw, io_wait, outb, outl, outw};
