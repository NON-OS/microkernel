// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/legacy/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/legacy/compat.rs"]
pub mod compat;

#[path = "../../../../../../../../src/hardware/broker/legacy/dispi.rs"]
pub mod dispi;
