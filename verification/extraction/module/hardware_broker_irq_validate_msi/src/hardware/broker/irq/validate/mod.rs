// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/irq/validate/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/hardware/broker/irq/validate/msi.rs"]
pub mod msi;

pub(super) use msi::validate_msi_request;
