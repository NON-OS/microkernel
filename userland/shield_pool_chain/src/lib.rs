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

//! The depth 26 shielded pool as the chain shows it. A `Pay` log with the
//! `pay` call that made it, and a `Transfer` log with its `settle` or
//! `handleOps` call, are read into the [`Event`]s the pool core scans, in
//! chain order. Every byte string a call carries is checked against the
//! keccak-256 its log holds, so a call that does not match its log is
//! refused before the core sees it.

mod calldata;
mod log;
mod pay;
mod refused;
mod settle;

pub use log::{Log, PAY_TOPIC, TRANSFER_TOPIC};
pub use pay::paid;
pub use refused::Refused;
pub use settle::settled;
pub use shielded_pool_core::scan::Event;
