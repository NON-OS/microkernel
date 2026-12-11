// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/syscall/abi/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/syscall/abi/tag.rs"]
pub mod tag;

pub use tag::tag4;
