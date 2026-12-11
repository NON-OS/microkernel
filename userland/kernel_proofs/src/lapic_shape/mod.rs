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

/*
 * The local APIC accessors took any offset under a promise from the caller.
 * They now refuse one not shaped as a register before it reaches the page
 * or the MSR range. The shape.rs of the kernel.
 */

#[path = "../../../../src/sys/apic/local/shape.rs"]
mod shape;

#[cfg(test)]
mod tests {
    use super::shape::shaped;

    #[test]
    fn every_register_offset_is_taken_and_nothing_else() {
        for reg in [0x020, 0x030, 0x0B0, 0x0F0, 0x100, 0x170, 0x300, 0x320, 0x3E0, 0x3F0] {
            assert!(shaped(reg), "{reg:#x}");
        }
        for reg in [0x024, 0x301, 0x3F8, 0x400, 0x1000, u32::MAX - 15] {
            assert!(!shaped(reg), "{reg:#x}");
        }
    }
}
