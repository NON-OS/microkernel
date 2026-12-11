// NONOS Operating System (AGPL-3.0-or-later)
//! Extraction root mirroring `src/arch/aarch64/gic/redistributor/device.rs`.
//!
//! The forwarding function exists because a Charon entry point cannot name
//! an inherent method. It adds no logic. It sits in the `gic` module
//! because `new` is visible only there, as in the kernel.

pub mod arch;
