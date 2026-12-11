// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/sys/io/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/sys/io/ops.rs"]
pub mod ops;

pub use ops::{inb, inl, inw, io_wait, outb, outl, outw};
