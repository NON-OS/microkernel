// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/layout/manager/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/layout/manager/state.rs"]
pub mod state;

pub use state::{kernel_end, kernel_sections, kernel_start};
