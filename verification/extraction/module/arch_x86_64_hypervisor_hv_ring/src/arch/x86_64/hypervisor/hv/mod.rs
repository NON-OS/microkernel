// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/hypervisor/hv/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/hypervisor/hv/message.rs"]
pub mod message;

#[path = "../../../../../../../../../src/arch/x86_64/hypervisor/hv/ring.rs"]
pub mod ring;

pub use message::{MESSAGE_BYTES, PAYLOAD_MAX};
