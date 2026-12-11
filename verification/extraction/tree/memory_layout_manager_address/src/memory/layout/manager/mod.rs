// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/layout/manager/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/layout/manager/address.rs"]
pub mod address;

pub use address::{in_kernel_space, in_user_space, is_canonical, range, selfref_l4_va};
