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

//! The x86_64 user context module: entry and saved-context aliases, RFLAGS
//! rules, staging a first user entry on a PCB, and the switch into a task.

mod aliases;
pub(crate) mod rflags;
mod setup;
mod switch;

pub use aliases::{SavedUser, UserEntry};
pub use setup::{setup_initial_user_pcb_x86_64, SetupError};
pub(crate) use switch::switch_to_user_pcb_x86_64;
