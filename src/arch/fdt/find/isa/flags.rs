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

//! `IsaFlags`: the RISC-V extensions read from the boot hart `riscv,isa`
//! (F, D, V, C, A and the Zkr entropy source).

// Resolved from the `riscv,isa` string on the cpu node of the boot hart.
#[derive(Debug, Clone, Copy, Default)]
pub struct IsaFlags {
    pub f: bool,
    pub d: bool,
    pub v: bool,
    pub c: bool,
    pub a: bool,
    /// Zkr: the `seed` CSR, the entropy source of the CPU (`riscv,isa` `_zkr`).
    pub zkr: bool,
}
