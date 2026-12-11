// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/hypervisor/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/hypervisor/leaves.rs"]
pub mod leaves;

pub use leaves::{Leaves, LEAF_BASE};
