// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/hardware/broker/reserved/wire.rs"]
pub mod wire;

pub use wire::{decode as decode_ranges, Reservation, IO, MAX_RANGES, MEMORY, RECORD_LEN};
