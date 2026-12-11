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

use super::rule::{merge16, COMMAND};

/// Status write-one-to-clear bits: Master Data Parity Error and 11 to 15.
const STATUS_W1C: u16 = 1 << 8 | 0xF800;

#[test]
fn a_command_write_never_writes_a_one_to_status() {
    // Every Status value with every Command value: the upper half written is
    // zero, so no latched error is cleared, and Command is what was asked.
    for status in 0..=u16::MAX {
        for value in [0u16, 0x0003, 0x0007, 0x0400, 0xFFFF] {
            let word = (status as u32) << 16 | 0x0147;
            let out = merge16(word, COMMAND, value);
            assert_eq!(out >> 16, 0, "status {status:#06x}");
            assert_eq!(out as u16, value);
        }
    }
    for value in 0..=u16::MAX {
        let out = merge16((STATUS_W1C as u32) << 16, COMMAND, value);
        assert_eq!(((out >> 16) as u16) & STATUS_W1C, 0, "value {value:#06x}");
        assert_eq!(out as u16, value);
    }
}

#[test]
fn any_other_half_write_keeps_its_neighbour() {
    for offset in (0u8..=0xFE).step_by(2) {
        if offset & 0xFC == COMMAND && offset & 2 == 0 {
            continue;
        }
        let word = 0xA5C3_5A3Cu32;
        let out = merge16(word, offset, 0x1234);
        let shift = (offset & 2) * 8;
        assert_eq!((out >> shift) as u16, 0x1234, "offset {offset:#x}");
        assert_eq!((out >> (16 - shift)) as u16, (word >> (16 - shift)) as u16, "offset {offset:#x}");
    }
    // Status itself written: Command, its neighbour, is kept.
    assert_eq!(merge16(0x0000_0147, COMMAND + 2, 0x0100), 0x0100_0147);
}
