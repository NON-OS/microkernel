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

//! The pixels of a wl_shm pool: found where its memfd is mapped now, from the
//! file offset it was mapped at, and read only at the shape of the buffer
//! inside the pool (guest/memfd_spans.rs, wayland/shm_fit.rs).

use crate::memfd_spans::MemfdSpan;

mod found;
mod shape;
mod wraps;

const PAGE: u64 = 4096;

fn span(id: u32, at: u64, len: u64, off: u64) -> MemfdSpan {
    MemfdSpan { id, at, len, off }
}
