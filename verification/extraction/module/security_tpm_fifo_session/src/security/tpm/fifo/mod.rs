// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/security/tpm/fifo/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/security/tpm/fifo/bus.rs"]
pub mod bus;

#[path = "../../../../../../../../src/security/tpm/fifo/fail.rs"]
pub mod fail;

#[path = "../../../../../../../../src/security/tpm/fifo/locality.rs"]
pub mod locality;

#[path = "../../../../../../../../src/security/tpm/fifo/recv.rs"]
pub mod recv;

#[path = "../../../../../../../../src/security/tpm/fifo/regs.rs"]
pub mod regs;

#[path = "../../../../../../../../src/security/tpm/fifo/send.rs"]
pub mod send;

#[path = "../../../../../../../../src/security/tpm/fifo/session.rs"]
pub mod session;
