// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/sys/apic/local_calibrate/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/sys/apic/local_calibrate/consts.rs"]
pub mod consts;

#[path = "../../../../../../../../src/sys/apic/local_calibrate/sane.rs"]
pub mod sane;
