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

//! The kernel stack of each CPU: the bank in the image used before the stack
//! window exists, and the move onto a window stack.

mod api;
mod register;
mod state;
mod types;

pub(crate) use api::run_on;
pub use api::{boot_cpu_onto_window, current_stack_pointer, get_kernel_stack, stack_remaining};
pub use state::{bank_base, MAX_CPUS};
pub use types::{KernelStack, KERNEL_STACK_SIZE};
