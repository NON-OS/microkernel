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

//! The broker's vector pool, its bind refusals and the request validators
//! (src/hardware/broker/irq), mounted by path, and their proofs.

#[path = "../../../../../../src/hardware/broker/irq/errors.rs"]
pub mod errors;
#[path = "../../../../../../src/hardware/broker/irq/bind/msix_share.rs"]
pub mod msix_share;
#[path = "../../../../../../src/hardware/broker/irq/slots/bitmap.rs"]
pub mod slots;
#[path = "../../../../../../src/hardware/broker/irq/types.rs"]
pub mod types;
#[path = "../../../../../../src/hardware/broker/irq/validate/mod.rs"]
pub mod validate;

#[cfg(test)]
mod aarch64_share_tests;
#[cfg(test)]
mod message_lock_tests;
#[cfg(test)]
mod pool_tests;
#[cfg(test)]
mod share_tests;
#[cfg(test)]
mod validate_tests;
