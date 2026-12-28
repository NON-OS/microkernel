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

//! The driver against windows, a ring and buffers in host memory, a device
//! that answers late, short or out of turn, a scripted interrupt line and
//! clock; and the orders in its source that only a boot runs.

pub mod bench;
pub mod device;
pub mod frames;
pub mod legacy_dev;
pub mod legacy_ports;
pub mod legacy_serve;
pub mod model;
pub mod rig;
pub mod script;
pub mod served;
pub mod source;

#[cfg(test)]
mod abi_tests;
#[cfg(test)]
mod barrier_tests;
#[cfg(test)]
mod bringup_tests;
#[cfg(test)]
mod chain_tests;
#[cfg(test)]
mod clock_tests;
#[cfg(test)]
mod data_tests;
#[cfg(test)]
mod discover_tests;
#[cfg(test)]
mod fields_tests;
#[cfg(test)]
mod hostile_used_tests;
#[cfg(test)]
mod instance_tests;
#[cfg(test)]
mod irq_tests;
#[cfg(test)]
mod legacy_len_tests;
#[cfg(test)]
mod legacy_tests;
#[cfg(test)]
mod order_tests;
#[cfg(test)]
mod parse_bounds_tests;
#[cfg(test)]
mod parse_read_tests;
#[cfg(test)]
mod parse_write_tests;
#[cfg(test)]
mod polled_tests;
#[cfg(test)]
mod recover_tests;
#[cfg(test)]
mod regs_tests;
#[cfg(test)]
mod reset_tests;
#[cfg(test)]
mod rollback_tests;
#[cfg(test)]
mod rules_tests;
#[cfg(test)]
mod size_tests;
#[cfg(test)]
mod slice_tests;
#[cfg(test)]
mod status_tests;
#[cfg(test)]
mod streak_span_tests;
#[cfg(test)]
mod streak_tests;
#[cfg(test)]
mod teardown_tests;
#[cfg(test)]
mod used_tests;
#[cfg(test)]
mod wait_tests;
#[cfg(test)]
mod wire_tests;
#[cfg(test)]
mod wrap_tests;
