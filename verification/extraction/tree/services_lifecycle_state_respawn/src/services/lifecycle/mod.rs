// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/services/lifecycle/` this crate reaches, each included by #[path].

pub mod state;

pub use state::CapsuleState;
