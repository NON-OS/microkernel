// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/reserved/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/reserved/wire.rs"]
pub mod wire;

pub use wire::{decode as decode_ranges, Reservation, IO, MAX_RANGES, MEMORY, RECORD_LEN};
