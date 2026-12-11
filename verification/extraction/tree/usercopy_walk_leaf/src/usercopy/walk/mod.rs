// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/usercopy/walk/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/usercopy/walk/leaf.rs"]
pub mod leaf;

pub(super) use leaf::UserLeaf;
