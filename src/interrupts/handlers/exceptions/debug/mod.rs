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

//! The #DB debug exception path: DR6 read and clear, the single step,
//! hardware breakpoint and task switch cases, and the finish that ends the
//! user group or halts; exports `handle` and `DebugInfo`.

mod clear;
mod finish;
mod handle;
mod handle_hardware_breakpoint;
mod handle_single_step;
mod handle_task_switch;
mod read;
mod types;

pub use handle::handle;
pub use types::DebugInfo;
