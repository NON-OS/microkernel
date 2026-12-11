// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/mmio_order/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/mmio_order/access.rs"]
pub mod access;

pub(crate) use access::{read_acquire, read_relaxed, write_relaxed, write_release};
