// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/described/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/described/window.rs"]
pub mod window;

pub use window::BusWindow;
