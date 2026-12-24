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

//! Whether a scanout grant may be used: as the NVMe driver holds its
//! grants, one shorter than the bytes asked, or not starting on a page of
//! the bus, is given back unused (dma_pair.rs) and read as refused.

const PAGE_MASK: u64 = 0xfff;

/// The broker's answer to a grant given back unused: EFAULT.
pub const E_GRANT_SHORT: i64 = -14;

/// A grant of `granted` bytes at bus page `iova` for `asked` bytes.
pub const fn whole(granted: u64, iova: u64, asked: u64) -> bool {
    granted >= asked && iova & PAGE_MASK == 0
}
