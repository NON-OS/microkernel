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

//! The riscv64 `ArchOps` backend, `Riscv64`, and its per-operation pieces:
//! halt, interrupt mask, CPU id, time CSR, TLB flush and `satp` switch.

mod address_space;
mod archops;
mod cpu_id;
mod halt;
mod irq_disable;
mod irq_enable;
mod irq_state;
mod time;
mod tlb;

pub use archops::Riscv64;
