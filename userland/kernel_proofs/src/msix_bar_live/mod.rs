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
 * An MSI-X entry is written through a BAR the caller described once. If the
 * device stopped decoding it or was given another base, the write landed on
 * whatever owns that physical address now. Each access first checks the
 * live Command and BAR registers; this is the comparison of the kernel.
 */

#[path = "../../../../src/drivers/pci/msi/bar_match.rs"]
mod bar_match;

#[cfg(test)]
mod tests {
    use super::bar_match::decodes_at;

    const ON: u16 = 0b10;

    #[test]
    fn a_bar_that_still_decodes_there_is_taken() {
        assert!(decodes_at(ON, 0xFEB0_0000, 0, 0xFEB0_0000));
        assert!(decodes_at(ON | 0b100, 0xFEB0_0008, 0, 0xFEB0_0000), "prefetchable 32-bit");
        assert!(decodes_at(ON, 0x0000_000C, 0x0000_0004, 0x4_0000_0000), "64-bit, both halves");
    }

    #[test]
    fn decode_off_moved_or_io_is_refused() {
        assert!(!decodes_at(0, 0xFEB0_0000, 0, 0xFEB0_0000), "memory decode off");
        assert!(!decodes_at(ON, 0xFEC0_0000, 0, 0xFEB0_0000), "moved");
        assert!(!decodes_at(ON, 0x0000_000C, 0x0000_0005, 0x4_0000_0000), "upper half moved");
        assert!(!decodes_at(ON, 0x0000_E001, 0, 0x0000_E000), "an I/O BAR");
    }

    #[test]
    fn the_window_is_mapped_only_after_the_bar_is_asked() {
        let w: String = include_str!("../../../../src/drivers/pci/msi/msix_window.rs").split_whitespace().collect();
        let ask = w.find("if!super::bar_live::still_decodes(address,bar_index,bar_base.as_u64()){returnErr(").expect("asked");
        assert!(ask < w.find("map_device_memory(PhysAddr").expect("mapped"));
    }
}
