// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/irq/validate/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/hardware/broker/irq/validate/intx.rs"]
pub mod intx;

pub(super) use intx::validate_intx_request;
