// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/paging/manager/shootdown/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/memory/paging/manager/shootdown/request.rs"]
pub mod request;

pub use request::ASID_KERNEL;
