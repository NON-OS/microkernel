// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/` this crate reaches, each included by #[path].

pub mod confine;

#[path = "../../../../../../../src/hardware/broker/va_window.rs"]
pub mod va_window;
