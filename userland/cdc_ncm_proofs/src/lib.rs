// NONOS Operating System (AGPL-3.0-or-later)
//! Host-runnable proofs for the CDC-NCM driver.

extern crate alloc;

#[path = "../../capsule_driver_cdc_ncm/src/ncm/mod.rs"]
pub mod ncm;

#[cfg(test)]
mod address_tests;
#[cfg(test)]
mod align_tests;
#[cfg(test)]
mod bind_tests;
#[cfg(test)]
mod bind_variant_tests;
/// The scripted NCM device, public to the fuzz targets under `fuzzing`.
#[cfg(any(test, feature = "fuzzing"))]
pub mod device;
#[cfg(test)]
mod function_tests;
#[cfg(test)]
mod hostile_chain_tests;
#[cfg(test)]
mod hostile_tests;
#[cfg(test)]
mod input_size_tests;
#[cfg(test)]
mod limits_tests;
#[cfg(test)]
mod link_tests;
#[cfg(test)]
mod ntb;
#[cfg(test)]
mod ntb32_tests;
#[cfg(test)]
mod ntb_audit_tests;
#[cfg(test)]
mod ntb_sweep;
#[cfg(test)]
mod ntb_sweep_tests;
#[cfg(test)]
mod rx_tests;
#[cfg(any(test, feature = "fuzzing"))]
pub mod spec;
#[cfg(test)]
mod tx_size_tests;
#[cfg(test)]
mod tx_tests;
