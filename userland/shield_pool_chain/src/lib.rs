// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The depth 26 shielded pool as the chain shows it. The pool logs every
//! byte a wallet reads: a `Pay` log carries the commitment, the asset and
//! the payment ciphertext, and a `Transfer` log the record and the queue
//! indices it inserted. Each log is read here into the [`Event`] the pool
//! core scans, with no transaction input, so a call that reached the pool
//! through another contract reads the same. A log of another event or of
//! another shape is refused before the core sees it.

mod calldata;
mod log;
mod pay;
mod refused;
mod transfer;

pub use log::{Log, PAY_TOPIC, TRANSFER_TOPIC};
pub use pay::paid;
pub use refused::Refused;
pub use shielded_pool_core::scan::Event;
pub use transfer::settled;

/// The event `log` is, whichever of the two the pool emits.
pub fn read(log: &Log) -> Result<Event, Refused> {
    match paid(log) {
        Err(Refused::NotTheLog) => settled(log),
        read => read,
    }
}
