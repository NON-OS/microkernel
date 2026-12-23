// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Intel Volume Management Device: the one function behind which a firmware set
//! to VMD or RAID puts the NVMe and SATA controllers, in a PCI domain of its
//! own. They reach memory through its Bus Master bit, and nothing turns that
//! bit on again, so it is never cleared. The ids are the ones of the kernel
//! (src/hardware/inventory/vmd.rs). Pure.

const INTEL: u32 = 0x8086;
const VMD: [u16; 13] = [
    0x201d, 0x28c0, 0x467f, 0x4c3d, 0x9a0b, 0xa77f, 0x7d0b, 0xad0b, 0xb06f, 0xb60b, 0xb07f, 0xd70b,
    0xd73b,
];

/// `id` is the first dword of configuration space: vendor low, device high.
pub fn is_intel_vmd(id: u32) -> bool {
    id & 0xFFFF == INTEL && VMD.contains(&((id >> 16) as u16))
}
