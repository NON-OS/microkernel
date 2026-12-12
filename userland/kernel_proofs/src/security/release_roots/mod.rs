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

//! Release roots, as the kernel holds them: the rule that may ask for one,
//! the table that keeps them, the layout of their kept list and what op 14
//! decides about it, each the own file of the kernel
//! (src/security/dev_roots).

#[cfg(test)]
#[path = "../../../../../src/security/dev_roots/early_rule.rs"]
mod early_rule;
#[cfg(test)]
#[path = "../../../../../src/security/dev_roots/latest.rs"]
mod latest;
#[path = "../../../../../src/security/dev_roots/release_rule.rs"]
pub mod release_rule;
#[cfg(test)]
#[path = "../../../../../src/security/dev_roots/restore_rule.rs"]
mod restore_rule;
#[cfg(test)]
#[path = "../../../../../src/security/dev_roots/seal_order.rs"]
mod seal_order;
#[cfg(test)]
mod sealed;
#[path = "../../../../../src/security/dev_roots/sealed_rule.rs"]
pub mod sealed_rule;
#[cfg(test)]
#[path = "../../../../../src/security/dev_roots/table.rs"]
mod table;

#[cfg(test)]
mod early_tests;
#[cfg(test)]
mod enrol_tests;
#[cfg(test)]
mod latest_tests;
#[cfg(test)]
mod restore_count_tests;
#[cfg(test)]
mod restore_fixture;
#[cfg(test)]
mod restore_place_tests;
#[cfg(test)]
mod restore_seal_tests;
#[cfg(test)]
mod seal_order_tests;
#[cfg(test)]
mod sealed_tests;
#[cfg(test)]
mod table_tests;
