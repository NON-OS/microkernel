// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/arch/x86_64/mmio_order/access.rs"]
pub mod access;

pub(crate) use access::{read_acquire, read_relaxed, write_relaxed, write_release};
