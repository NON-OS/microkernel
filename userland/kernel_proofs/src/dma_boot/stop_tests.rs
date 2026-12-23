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

//! Stopping a function over a fake Command register, as the kernel does.

use super::stop_rule::{stop, Command, BUS_MASTER};

struct Reg {
    value: u16,
    /// Ignores writes: a function whose Bus Master is fixed on.
    stuck: bool,
    /// Reads as all ones: a function gone.
    gone: bool,
    /// Will not read at all: config space unreachable.
    unread: bool,
    writes: u32,
}

impl Command for Reg {
    fn clear(&mut self, bits: u16) {
        self.writes += 1;
        if !self.stuck {
            self.value &= !bits;
        }
    }
    fn read(&self) -> Option<u16> {
        (!self.unread).then_some(if self.gone { 0xFFFF } else { self.value })
    }
}

fn reg(value: u16) -> Reg {
    Reg { value, stuck: false, gone: false, unread: false, writes: 0 }
}

#[test]
fn a_stop_counts_only_when_bus_master_reads_back_clear() {
    let mut r = reg(0x0006);
    assert!(stop(&mut r));
    assert_eq!((r.value, r.writes), (0x0002, 1), "memory space kept, mastering cleared once");
    let mut stuck = Reg { stuck: true, ..reg(0x0006) };
    assert!(!stop(&mut stuck), "a bit that will not clear");
    let mut gone = Reg { gone: true, ..reg(0x0006) };
    assert!(!stop(&mut gone), "a function that reads all ones");
    let mut unread = Reg { unread: true, ..reg(0x0002) };
    assert!(!stop(&mut unread), "a register that will not read, though the write took");
    assert_eq!(BUS_MASTER, 1 << 2);
}
