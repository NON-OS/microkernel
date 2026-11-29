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

// The loader's relocation bound: a write is admitted only when it lies wholly
// inside one writable segment (`covers`). The relocation pass asks it of every
// RELATIVE place before the store.
#[allow(dead_code)]
#[path = "../../../../src/elf/loader/core/writable.rs"]
pub mod writable;

// How the store splits a span into the parts that fall in one page each; an
// aligned relocation word is always a single part.
#[allow(dead_code)]
#[path = "../../../../src/memory/asid_store/pieces.rs"]
mod pieces;

/// `pieces::piece`, its fields as a tuple: the page, the offset in it, the
/// bytes already written and the piece's length. `piece` is private to the
/// store, so the harnesses reach it through this.
pub fn piece(va: u64, done: usize, total: usize) -> Option<(u64, usize, usize, usize)> {
    pieces::piece(va, done, total).map(|p| (p.page, p.offset, p.done, p.len))
}

/// The store's page size.
pub const PAGE: u64 = pieces::PAGE;
