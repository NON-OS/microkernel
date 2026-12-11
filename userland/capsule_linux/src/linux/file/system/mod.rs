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

//! The declared system, the family measured use of it, and its storage room.

/*
 * What the family is told about the system it runs on, and what it
 * has used of it.
 */

pub mod cpu;
pub mod declared;
pub mod load;
pub mod machine;
mod machine_header;
pub(super) mod space;
pub use machine_header::free_kb;
