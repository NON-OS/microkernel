// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/boot/` this crate reaches, each included by #[path].

pub mod handoff;

pub use handoff::{HANDOFF_MAGIC, HANDOFF_VERSION};
