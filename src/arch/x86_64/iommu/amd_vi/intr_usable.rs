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
//! Whether AMD interrupt remapping can be put in service. A unit that remaps
//! interrupts is named, in its IVHD, with the I/O APIC whose lines it
//! takes (a special entry, 48882 5.2.2.2); QEMU writes that entry only with
//! intremap on, and a unit without it drops every message a device sends
//! through a remapping table. With no I/O APIC named, the kernel keeps the
//! device table refusing message interrupts and binds none, so a driver
//! falls back to its line or to polling at once rather than waiting on an
//! interrupt the unit never delivers. Pure, so the host proofs hold it.

/// Remapping is usable when the IVRS names one of the `ioapics` the MADT
/// lists (`named` of them), or the MADT lists none at all.
pub const fn remap_usable(ioapics: usize, named: usize) -> bool {
    ioapics == 0 || named > 0
}
