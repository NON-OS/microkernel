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

//! The disks a person can choose from, as both the window and the command
//! line show them: one description per device, what it holds now, what it
//! calls itself, and the word that confirms it.

mod booted;
mod chosen;
mod confirm;
mod contents;
mod describe;
mod fault;
pub mod in_use;
mod installed;
mod probe;
mod rows;
mod same_disk;
mod scan;
mod survey;
mod survey_count;
mod target;
mod tools_gate;
mod word;

pub use contents::Contents;
pub use installed::running_installed;
pub use scan::{scan, survey};
pub use survey::{Disk, Survey};
pub use target::TargetDisk;
pub use tools_gate::tools_gate_for;
pub use word::the_one;
