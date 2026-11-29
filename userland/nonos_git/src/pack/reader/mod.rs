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
//! Reading a whole pack into resolved objects.

mod chain;
mod object;
mod one;
mod read;
mod resolve;

/// The longest an entry header can be: the type and size byte, nine more
/// size bytes, and a base named by 20-byte id. A longer size field is
/// refused by the varint reader.
pub(super) const HEADER_MAX: usize = 32;

pub use object::PackObject;
pub use one::read_at;
pub use read::read_pack;
