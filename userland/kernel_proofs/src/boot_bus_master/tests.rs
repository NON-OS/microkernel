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

use super::rule::{after_assign, while_sizing, IO_SPACE, MEMORY_SPACE};

const DECODERS: u16 = IO_SPACE | MEMORY_SPACE;
/// The Bus Master Enable of the Command register, bit 2.
const BUS_MASTER: u16 = 1 << 2;

#[test]
fn the_boot_pass_never_turns_bus_mastering_on() {
    // Every value a Command register can hold: Bus Master leaves as it came.
    for found in 0..=u16::MAX {
        for (io, mem) in [(false, false), (true, false), (false, true), (true, true)] {
            let left = after_assign(found, io, mem);
            assert_eq!(left & BUS_MASTER, found & BUS_MASTER, "found {found:#06x}");
        }
        assert_eq!(while_sizing(found) & BUS_MASTER, found & BUS_MASTER, "found {found:#06x}");
    }
}

#[test]
fn the_decoders_are_off_while_sizing_and_on_only_where_a_bar_is_placed() {
    // Every Command value and every pair of placed kinds (NKA-2026-040).
    for found in 0..=u16::MAX {
        assert_eq!(while_sizing(found) & DECODERS, 0);
        for (io, mem) in [(false, false), (true, false), (false, true), (true, true)] {
            let left = after_assign(found, io, mem);
            assert_eq!(left & IO_SPACE != 0, io || found & IO_SPACE != 0, "{found:#06x} io {io}");
            assert_eq!(left & MEMORY_SPACE != 0, mem || found & MEMORY_SPACE != 0, "{found:#06x}");
            // Nothing else the register held is touched.
            assert_eq!(left & !DECODERS, found & !DECODERS);
        }
    }
    assert_eq!(after_assign(0, false, false), 0, "no placed BAR, no decoder turned on");
}
