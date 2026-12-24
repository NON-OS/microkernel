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

//! What the ACPI service says, in plain words, when its heap refuses a
//! block: the heap's own `[HEAP] refused` line gives the numbers, this one
//! what a person loses. The process then ends and init starts it again
//! (watch_rule), so the line says that too. Given to the heap before it is
//! bound, since it needs none. Pure: capsule_acpi_proofs holds it.

/// Said after the heap's line, followed by the block and the heap in KiB.
pub const WORDS: &[u8] = b"[ACPI] out of memory: the ACPI service stops; battery, lid, button \
and fan events go unseen until it is started again";
