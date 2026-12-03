// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/arch/x86_64/hypervisor/hv/message.rs"]
pub mod message;

#[path = "../../../../../../../../../src/arch/x86_64/hypervisor/hv/ring.rs"]
pub mod ring;

pub use message::{MESSAGE_BYTES, PAYLOAD_MAX};
