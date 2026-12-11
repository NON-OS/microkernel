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

//! MkThreadRedirect on aarch64 (adr/0002-thread-redirect.md): the kernel
//! SME slot, with the move of its area and TPIDR2_EL0 into a redirect held
//! context and back, and the FP/SIMD context a handler starts on.

#[path = "../../../../../src/arch/aarch64/fpu/context.rs"]
pub mod context;
#[cfg(test)]
mod shape_tests;
#[path = "../../../../../src/arch/aarch64/fpu/sme_layout.rs"]
pub mod sme_layout;
#[path = "../../../../../src/arch/aarch64/fpu/sme_slot.rs"]
pub mod sme_slot;
#[cfg(test)]
mod sme_tests;
