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

//! Kernel-side glue for the driver of the keyboard of an Apple silicon Mac:
//! embed and spawn it. No capsule reaches it
//! (`services/registry/held_table.rs`), and it alone takes the records of
//! that keyboard (`syscall/microkernel/apple_hid_read.rs`).

mod embed;
mod spawn;
mod state;

pub use spawn::{spawn_driver_apple_hid_capsule, SpawnError};
pub use state::shared_state;
