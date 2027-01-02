// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the SMMUv3 driver. `smmu` mirrors the
//! kernel's module layout so the mounted files sit where they do there.

pub mod smmu;

#[cfg(test)]
mod bench;
#[cfg(test)]
mod domain_end_tests;
#[cfg(test)]
mod driver_tests;
#[cfg(test)]
mod error_report_tests;
#[cfg(test)]
mod frames;
#[cfg(test)]
mod interrupt_tests;
#[cfg(test)]
mod kernel;
#[cfg(test)]
mod memory;
#[cfg(test)]
mod page_table_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod registers;
#[cfg(test)]
mod reset_tests;
#[cfg(test)]
mod stream_entry_tests;
#[cfg(test)]
mod watch;
#[cfg(test)]
use kernel::{arch, log, sys};

#[cfg(test)]
mod encode_tests;
#[cfg(test)]
mod event_tests;
#[cfg(test)]
mod idr_tests;
#[cfg(test)]
mod queue_tests;
#[cfg(test)]
mod window_tests;
