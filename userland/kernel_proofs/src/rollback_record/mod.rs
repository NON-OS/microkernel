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

//! The rollback record, version 2: the kernel's type and the rule it reads
//! the record by (boot/handoff/types/rollback.rs, rollback_rule.rs), and the
//! MkBootFacts record built from it (security/boot/facts_record.rs).

#[path = "../../../../src/security/boot/facts_record.rs"]
pub mod facts_record;
#[path = "../../../../src/boot/handoff/types/rollback.rs"]
pub mod rollback;
#[path = "../../../../src/boot/handoff/types/rollback_rule.rs"]
pub mod rollback_rule;

/// The reader of the programs, unchanged, held to the encoder of the kernel.
#[cfg(test)]
#[path = "../../../libc/src/boot_facts/record.rs"]
mod libc_facts_record;

#[cfg(test)]
mod facts_read_tests;
#[cfg(test)]
mod facts_tests;
#[cfg(test)]
mod module_tests;
#[cfg(test)]
mod tests;
