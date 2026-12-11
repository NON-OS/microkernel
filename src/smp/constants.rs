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

//! SMP constants: `MAX_CPUS`, the per-CPU stack size and the physical
//! address of the AP trampoline.

pub const MAX_CPUS: usize = 256;

pub const PERCPU_STACK_SIZE: usize = 64 * 1024;

pub const AP_TRAMPOLINE_ADDR: u64 = 0x8000;
