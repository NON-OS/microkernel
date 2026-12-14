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
 * What the flags argument of MkMmap may carry. The rule is included by path from
 * the kernel (syscall/microkernel/memory/consts.rs flags_refused).
 */

#[cfg(test)]
mod bits_tests;
#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/memory/consts.rs"]
#[allow(dead_code)]
mod consts;
#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/memory/page_bits.rs"]
mod page_bits;
#[cfg(test)]
mod size_tests;
#[cfg(test)]
mod tests;
// What MkMprotect refuses, by the same constants, and the lock it holds.
#[cfg(test)]
#[path = "../mprotect_rule/mod.rs"]
mod mprotect_rule;
// The rules of MkMprotect, mounted next to the constants and page bits
// they read (super::consts, super::page_bits), as in the kernel.
#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/memory/protect_chunks.rs"]
mod protect_chunks;
#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/memory/protect_leaves.rs"]
mod protect_leaves;
#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/memory/protect_range.rs"]
mod protect_range;
#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/memory/protect_rule.rs"]
mod protect_rule;
#[cfg(test)]
#[path = "../../../../src/memory/paging/manager/mapping/reprotect_bits.rs"]
mod reprotect_bits;
#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/memory/space_claims.rs"]
mod space_claims;
