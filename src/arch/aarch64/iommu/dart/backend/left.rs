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

//! The line of the kernel log for each stream firmware left on in a DART the
//! driver took. The raw words name physical memory: they go nowhere else.

use crate::sys::serial::Line;

use super::super::left::Left;

pub(super) fn say(phandle: u32, left: &Left) {
    let mut l = Line::new();
    l.str(b"[DART] unit ").hex(u64::from(phandle)).str(b" taken; PROTECT was ");
    l.hex(u64::from(left.protect)).end();
    for h in left.held.iter().flatten() {
        let mut l = Line::new();
        l.str(b"[DART]  stream ").dec(u64::from(h.stream)).str(b" ");
        l.str(left.was(h.stream).map_or("", |w| w.text()).as_bytes());
        l.str(b": TCR ").hex(u64::from(h.tcr));
        match h.ttbr {
            Some(word) => l.str(b" TTBR ").hex(u64::from(word)).end(),
            None => l.str(b", no TTBR valid").end(),
        }
    }
    if left.more > 0 {
        Line::new().str(b"[DART]  and ").dec(u64::from(left.more)).str(b" streams more").end();
    }
}
