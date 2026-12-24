// NONOS Operating System (AGPL-3.0-or-later)
//! Host-runnable proofs for the e1000 driver device-facing descriptor
//! rings.
//!
//! The RX and TX rings are plain data over DMA memory, so the proofs build
//! real rings over host arrays of the real `repr(C)` descriptor layout,
//! write hostile device-side fields, and run the real `consume` and `post`.
//! Nothing is shimmed.

// The server loop allocates its buffers through `alloc`, as in the capsule.
extern crate alloc;

#[path = "../../capsule_driver_e1000/src/constants/mod.rs"]
pub mod constants;
#[path = "../../capsule_driver_e1000/src/discover.rs"]
pub mod discover;
#[path = "../../capsule_driver_e1000/src/protocol/mod.rs"]
pub mod protocol;
// Upstream descriptor accessors are unsafe fns without a # Safety section;
// kept as they ship.
pub mod init;
#[path = "../../capsule_driver_e1000/src/queue/mod.rs"]
pub mod queue;
pub mod regs;
#[path = "../../capsule_driver_e1000/src/report/mod.rs"]
pub mod report;
/// The console lines the shim keeps, for the fuzz crate.
#[cfg(feature = "fuzzing")]
pub mod shim {
    pub use nonos_libc::take_logged;
}
pub mod server;
pub mod setup;

#[cfg(test)]
mod batch_limit_tests;
#[cfg(any(test, feature = "fuzzing"))]
pub mod batch_ring;
#[cfg(test)]
mod batch_tests;
#[cfg(test)]
mod conformance;
#[cfg(test)]
mod decode_refusal_tests;
#[cfg(test)]
mod e1000_tests;
#[cfg(any(test, feature = "fuzzing"))]
#[path = "conformance/memory.rs"]
pub mod memory;
#[cfg(test)]
mod report_tests;

#[cfg(kani)]
mod kani_proofs;
