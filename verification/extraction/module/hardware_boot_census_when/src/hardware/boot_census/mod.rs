// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/boot_census/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/hardware/boot_census/when.rs"]
pub mod when;

pub use when::whole_lines;
pub use when::WAIT_MS;
