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

//! Legacy fixed windows: declares `attach`, `compat` and `dispi` and
//! re-exports `attach`, which adds a function fixed I/O windows to its
//! broker record.

mod attach;
// The PIO broker reads the IDE rule again when a bind names a fixed line.
pub(in crate::hardware::broker) mod compat;
mod dispi;

pub(in crate::hardware::broker) use attach::attach;
