// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/phys/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/phys/types/frame.rs"]
pub mod frame;

pub use frame::{Frame, PhysFrame};
