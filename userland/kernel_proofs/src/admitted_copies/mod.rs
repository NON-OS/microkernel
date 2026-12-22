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

//! The admitted-copies rule (src/kernel_core/process_spawn/capsule_spawn/
//! admitted_copies/table.rs): an exact copy of an admitted program found by
//! its measurement with the grant of the original; one changed byte, another
//! length or an unknown program found by none; a narrower parent giving
//! narrower caps; a full table refusing what it does not hold; and a copy
//! admitted only as its parent re-running itself, with no endpoint unless the
//! parent registers services (copy_rule.rs).

#[path = "../../../../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/table.rs"]
mod table;

#[path = "../../../../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/copy_rule.rs"]
mod copy_rule;

#[cfg(test)]
mod copy_reason_tests;
#[cfg(test)]
mod copy_tests;
#[cfg(test)]
mod slot_tests;
#[cfg(test)]
mod tests;
