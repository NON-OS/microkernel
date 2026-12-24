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

//! Every command the ANS can be sent. The SSD holds macOS, so for a
//! namespace there is one, a read, and it names namespace 1 by construction.
//! A write, a flush, a trim, a format or another namespace cannot be written
//! down here.

pub use super::ans_buffer::Buffer;

/// A read of namespace 1, which only `Namespace::read` (ans_read.rs) makes.
/// Its buffer says how many blocks.
#[derive(Debug, PartialEq, Eq)]
pub struct Read {
    pub(super) lba: u64,
    pub(super) buffer: Buffer,
}
