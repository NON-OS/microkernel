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
 * K.5: the run a SERVES capsule launched ends with that capsule's process,
 * and so does a start still queued when the launcher left; included by path.
 */

#[path = "../../../../src/userspace/capsule_linux/served_run_rule.rs"]
pub mod rule;
#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "../../../../src/userspace/capsule_linux/family.rs"]
mod family;
#[cfg(test)]
#[path = "../../../../src/userspace/capsule_linux/keep_rule.rs"]
mod keep_rule;
#[cfg(test)]
mod keep_tests;

// The give back of a terminal-run slot after a spawn that admitted nothing.
#[cfg(test)]
#[path = "../../../../src/userspace/capsule_linux/terminal/slot_rule.rs"]
mod slot_rule;
#[cfg(test)]
mod slot_tests;
