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

//! Where no page of a guest goes, though it lies in user space: the two
//! windows the broker keeps in every address space for device registers and
//! DMA buffers. The kernel backs nothing there for a guest, so a mapping put
//! in one is taken and then fails at its first commit.

/// (start, end) of each, in address order. Keep in sync with
/// src/hardware/broker/windows.rs.
pub const DEVICE_WINDOWS: [(u64, u64); 2] = [
    (0x0000_0080_0000_0000, 0x0000_0090_0000_0000),
    (0x0000_00A0_0000_0000, 0x0000_00B0_0000_0000),
];

/// The end of the last window `[at, at + len)` meets, or None when it meets
/// neither.
pub fn window_met(at: u64, len: u64) -> Option<u64> {
    let end = at.saturating_add(len);
    DEVICE_WINDOWS.iter().rev().find(|&&(lo, hi)| at < hi && lo < end).map(|&(_, hi)| hi)
}
