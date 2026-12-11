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
//! GGUF, the file format the pinned models ship in, read in place: the
//! header is parsed from the first bytes of the file and every string, array
//! and tensor is a range into them.

mod cursor;
mod file;
mod lookup;
mod prune;
mod rewrite;
mod split;
mod tensor;
mod value;

pub use cursor::GgufError;
pub use file::Gguf;
pub use rewrite::{Piece, Rewrite};
pub use split::PART_ALIGN;
pub use tensor::TensorInfo;
pub use value::{Value, ValueKind};
