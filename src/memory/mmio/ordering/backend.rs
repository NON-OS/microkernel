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

//! The MMIO ordering backend: re-exports the per-architecture fences and
//! acquire, release and relaxed accesses from `arch::common::mmio_order`.

// The per-architecture accesses and barriers (arch::common::mmio_order).
pub(super) use crate::arch::common::mmio_order::{
    fence_full, fence_reads, fence_writes, read_acquire, read_relaxed, write_relaxed, write_release,
};
