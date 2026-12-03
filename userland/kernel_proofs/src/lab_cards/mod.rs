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
/*
 * A lab build's card: who may reach it, which function its driver may
 * claim, and the location it is built with. The kernel's own files, mounted
 * by path; the tests run them and the Kani harnesses prove them for every
 * input.
 */

#[path = "../../../../src/services/registry/nics.rs"]
pub mod nics;

pub mod held;

// The pins' rule, for the Kani harness; the tests run it in the kernel's own
// table through driver_scope.
#[cfg(kani)]
#[path = "../../../../src/hardware/broker/scope_pin.rs"]
pub mod scope_pin;

#[path = "../../../../build_lab_nic_rule.rs"]
pub mod bdf;

#[cfg(kani)]
mod kani;
#[cfg(test)]
mod tests;
