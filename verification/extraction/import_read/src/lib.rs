// NONOS Operating System (AGPL-3.0-or-later)
//! Extraction root for the direct reads of Tide: the bounds rule
//! (block_device::import_read_rule) and the lend rule
//! (broker::dma::import::lend_rule), each the file that ships.

#![no_std]
// The shipped files keep their items pub(crate), as the kernel has them;
// nothing in this crate calls them, since Charon reads them from the
// `starts` crates.json names, as the root of irq does.
#![allow(dead_code)]

#[path = "../../../../src/hardware/block_device/import_read_rule.rs"]
pub mod import_read_rule;

#[path = "../../../../src/hardware/broker/dma/import/lend_rule.rs"]
pub mod lend_rule;
