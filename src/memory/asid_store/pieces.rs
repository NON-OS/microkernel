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

//! Span splitting for address space stores: `Piece` and `piece`, the part
//! of a byte span that falls in one 4 KiB page.

/// One 4 KiB page.
pub(super) const PAGE: u64 = 4096;

/// The part of a span that falls in one page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Piece {
    /// The page-aligned address of the page.
    pub page: u64,
    /// Where in that page the piece starts.
    pub offset: usize,
    /// Where in the caller bytes the piece starts.
    pub done: usize,
    /// How many bytes the piece holds; never more than `PAGE - offset`.
    pub len: usize,
}

/// The piece of `[va, va + total)` that starts `done` bytes in. It runs to
/// the end of the page of that byte or of the span, whichever is nearer. None
/// once `done` reaches `total`, or when the address of byte `done` does not
/// fit in a u64.
pub(super) fn piece(va: u64, done: usize, total: usize) -> Option<Piece> {
    if done >= total {
        return None;
    }
    let at = va.checked_add(done as u64)?;
    let page = at & !(PAGE - 1);
    let offset = (at - page) as usize;
    let len = (PAGE as usize - offset).min(total - done);
    Some(Piece { page, offset, done, len })
}
