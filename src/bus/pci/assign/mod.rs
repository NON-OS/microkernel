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

//! PCI BAR assignment for functions firmware left unassigned: window
//! bookkeeping, BAR sizing, aligned carving, command register rules and
//! the `assign_unassigned` pass.

mod access;
pub(crate) mod boot_command;
mod carve;
mod clear;
pub(crate) mod command_rule;
mod device;
pub(crate) mod half_write;
mod held;
mod held_ranges;
mod note;
mod run;
mod size;
mod window;

pub use run::assign_unassigned;
pub use window::set_windows;
