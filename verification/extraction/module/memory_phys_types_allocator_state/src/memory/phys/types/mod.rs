// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/phys/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/phys/types/allocator_state.rs"]
pub mod allocator_state;

pub use allocator_state::AllocatorState;
