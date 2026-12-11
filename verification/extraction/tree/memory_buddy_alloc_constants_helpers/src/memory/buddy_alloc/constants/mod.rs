// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/buddy_alloc/constants/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/buddy_alloc/constants/helpers.rs"]
pub mod helpers;

#[path = "../../../../../../../../src/memory/buddy_alloc/constants/orders.rs"]
pub mod orders;

#[path = "../../../../../../../../src/memory/buddy_alloc/constants/sizes.rs"]
pub mod sizes;

pub use helpers::*;
pub use orders::*;
pub use sizes::*;
