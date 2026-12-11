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

//! The AMD RDNA2 and RDNA3 driver parts that need no card (row G1 of
//! docs/arcology/gpu.md). Nothing here touches a register: it decides, from
//! values the capsule reads, what the capsule may do next.

#![no_std]

pub mod firmware;
pub mod pci;
pub mod regs;
pub mod ring;
pub mod vram;

pub use pci::{identify, Family, Function, Rdna, Refusal};
