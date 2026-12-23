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

//! The per-INTID handler table: registering a handler for the kernel or a
//! capsule, releasing it, and dispatching an acknowledged interrupt to it.

mod dispatch;
mod register;
mod state;

pub use dispatch::dispatch;
pub use register::{
    holds_kernel_handler, is_handled, register, register_for_capsule, unregister,
    unregister_for_capsule, GicIrqError,
};
