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
//! The direct reads of Tide: model files laid on the disk as plan imports, read
//! by the drive into a surface the kernel lends it, each block checked.

pub mod blocks;
pub mod checked;
mod reader;
mod ready;
mod said;
mod source;
mod surface;

pub use checked::Fail;
pub use reader::Direct;
pub use said::open_said;
