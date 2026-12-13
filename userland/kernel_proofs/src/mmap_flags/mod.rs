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
#[path = "../../../../src/syscall/microkernel/memory/consts.rs"]
#[allow(dead_code)]
mod consts;
#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/memory/page_bits.rs"]
mod page_bits;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod size_tests;
#[cfg(test)]
mod bits_tests;
