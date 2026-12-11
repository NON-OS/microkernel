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

//! PLIC register-map offsets and strides, the source and hart limits and
//! the default base address.

pub(super) const PRIORITY_BASE: u64 = 0x0000;
pub(super) const PENDING_BASE: u64 = 0x1000;
pub(super) const ENABLE_BASE: u64 = 0x2000;
pub(super) const THRESHOLD_BASE: u64 = 0x20_0000;
pub(super) const CLAIM_BASE: u64 = 0x20_0004;
pub(super) const ENABLE_STRIDE: u64 = 0x80;
pub(super) const CONTEXT_STRIDE: u64 = 0x1000;
pub(super) const MAX_INTERRUPTS: u32 = 1024;
/// A PLIC has at most 15872 contexts; hart h uses S-mode context 2h + 1.
pub(super) const MAX_HARTS: usize = 15872 / 2;
pub(super) const DEFAULT_BASE: u64 = 0x0C00_0000;
