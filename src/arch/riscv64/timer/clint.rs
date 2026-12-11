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

//! The riscv64 CLINT: the `Clint` device, its base address, software IPIs
//! and the `mtime`/`mtimecmp` timer calls.

mod constants;
mod device;
mod ipi;
mod state;
mod timer;

pub use device::Clint;
pub use ipi::{clear_ipi, is_ipi_pending, send_ipi};
pub use state::{clint_base, set_clint_base};
pub use timer::{clear_timer_interrupt, read_mtime, set_timer_interrupt};
