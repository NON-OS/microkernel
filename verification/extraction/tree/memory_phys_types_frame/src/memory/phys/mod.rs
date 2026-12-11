// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/phys/` this crate reaches, each included by #[path].

pub mod types;

pub use types::{Frame, PhysFrame};
