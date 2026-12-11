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

//! `Outcome`: whether the loader passed no device tree, one that parsed, or
//! one refused as broken, with the reason.

/// What became of the pointer the loader left in x0.
pub enum Outcome {
    /// x0 was zero: QEMU ELF boot, or a loader that passes no tree.
    NoTree,
    Parsed,
    /// A tree was handed over and cannot be trusted. Booting on the virt
    /// defaults instead would drive a real board at the addresses of QEMU.
    Broken(&'static [u8]),
}
