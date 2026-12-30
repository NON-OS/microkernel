// NONOS Operating System (AGPL-3.0-or-later)
//! Host-runnable proofs for the USB mass-storage driver untrusted-input
//! parsers.

// The included driver files take `Vec` from `alloc`, as a no_std crate does.
extern crate alloc;
// The driver xhci/call.rs calls driver.xhci0 through nonos_libc; here that
// is this crate, whose root has the scripted controller end of the call.
extern crate self as nonos_libc;
pub(crate) use xhci::mk_ipc_call_timeout;

/// the ipc_call of libc, on the stand-in driver.xhci0 above, waiting as asked.
pub(crate) fn ipc_call(endpoint: u64, req: &[u8], resp: &mut [u8], timeout_ms: u64) -> i64 {
    mk_ipc_call_timeout(
        endpoint,
        req.as_ptr(),
        req.len(),
        resp.as_mut_ptr(),
        resp.len(),
        timeout_ms,
    )
}

#[path = "../../capsule_driver_usb_msc/src/bot/mod.rs"]
pub mod bot;
/// The clock of the driver, kept by the tests.
pub mod clock;
#[path = "../../capsule_driver_usb_msc/src/descriptors/mod.rs"]
pub mod descriptors;
pub mod disk;
#[path = "../../capsule_driver_usb_msc/src/protocol/mod.rs"]
pub mod protocol;
#[path = "../../capsule_driver_usb_msc/src/scan/mod.rs"]
pub mod scan;
mod scan_default;
#[path = "../../capsule_driver_usb_msc/src/scsi/mod.rs"]
pub mod scsi;
#[path = "../../capsule_driver_usb_msc/src/span/mod.rs"]
pub mod span;
#[path = "../../capsule_driver_usb_msc/src/state/mod.rs"]
pub mod state;
/// The device behind driver.xhci0, scripted, where `disk` calls it.
pub mod xhci;

/// A seeded sweep over BOT commands.
#[cfg(test)]
mod bot_sweep;
/// A seeded sweep over the SCSI answers a disk is sized and flushed by.
#[cfg(test)]
mod scsi_sweep;

#[cfg(test)]
mod again_tests;
#[cfg(any(test, feature = "harness"))]
pub mod answers;
#[cfg(test)]
mod bot_sweep_tests;
#[cfg(test)]
mod change_tests;
#[cfg(test)]
mod csw_shape_tests;
#[cfg(test)]
mod deadline_tests;
#[cfg(any(test, feature = "harness"))]
pub mod fixture;
#[cfg(test)]
mod host_slow_tests;
#[cfg(test)]
mod hostile_config_tests;
/// Configurations a hostile or broken device might send.
#[cfg(test)]
pub mod hostile_configs;
#[cfg(any(test, feature = "harness"))]
pub mod kernel;
#[cfg(test)]
mod scsi_sweep_tests;
#[cfg(test)]
mod sense_tests;
#[cfg(any(test, feature = "harness"))]
pub mod server;
#[cfg(any(test, feature = "harness"))]
pub mod serving;
#[cfg(any(test, feature = "harness"))]
pub mod sticks;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod uas_tag_tests;
#[cfg(test)]
mod uas_tests;

#[cfg(kani)]
mod kani_proofs;
