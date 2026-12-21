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
 * What MkCapsuleLoad, MkProcSpawn and MkCapsuleVerify accept as each
 * the length of artifact, checked before a byte is copied, and the pieces the
 * copy yields the CPU between (NKA-2026-051). The file of the kernel.
 */

#[path = "../../../../src/syscall/microkernel/capsule_load/bounds.rs"]
pub mod bounds;
// The bytes each call holds, given back on drop or by the teardown of its
// thread.
#[cfg(test)]
mod copied_glue_tests;
#[cfg(test)]
mod glue_tests;
#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/capsule_load/held_bytes.rs"]
mod held_bytes;
#[cfg(test)]
mod held_bytes_tests;
#[cfg(test)]
mod hold_tests;
// The copies each call keeps off its stack, freed by the teardown of a
// thread killed while its copy yields.
#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/capsule_load/shelf.rs"]
mod shelf;
#[cfg(test)]
mod shelf_glue_tests;
#[cfg(test)]
mod shelf_tests;
#[cfg(test)]
mod tests;
// A verdict bound to the image it was made from (ADR 0004, the checks page):
// the comparison of the kernel, and the callers of the image and its checks.
#[cfg(test)]
#[path = "../../../../src/security/capsule_attest/bound.rs"]
mod bound;
#[cfg(test)]
mod measured_callers_tests;
#[cfg(test)]
mod measured_tests;
#[cfg(test)]
mod source_code;
#[cfg(test)]
mod staged_tests;
#[cfg(test)]
mod start_refusal_tests;
#[cfg(test)]
mod tokens;
#[cfg(test)]
mod verdict_authority_tests;
#[cfg(test)]
mod verdict_makers_tests;
#[cfg(test)]
mod verdict_tests;
