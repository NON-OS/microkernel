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

//! The readers of the 128-byte base block: its identity, size, timings of
//! every kind, and the 18-byte descriptors.

pub mod cvt3;
pub mod descriptor;
pub mod dtd;
pub mod dtd_decode;
pub mod est3;
pub mod established;
pub mod ident;
pub mod range;
pub mod size;
pub mod sound;
pub mod standard;
pub mod text;
pub mod timings;
