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

//! The reader of a drive over any sector read: the drive opened and checked
//! (signatures, serial, group list, table), then files read a chunk at a
//! time, each chunk checked before a byte of it is used. read_at keeps
//! checked chunks in a cache bounded in bytes; stream_at reads into the
//! caller buffer and keeps nothing but the digest groups.

mod cache;
mod chunk;
mod open;
mod read;
mod sectors;
mod stream;

pub use open::{Drive, Span};
pub use sectors::Sectors;
