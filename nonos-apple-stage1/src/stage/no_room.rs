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

//! The panel when the execute window cannot hold the kernel: the window, the
//! bytes the kernel needs and what is in use, since where iBoot put its
//! blocks is known only on the machine that stops.

use super::report::stop;
use super::stop::Stop;
use crate::fbcon::Console;
use crate::kernel_load::Layout;

pub(super) fn window(
    con: &mut Option<Console>,
    layout: &Layout,
    window: Option<(u64, u64)>,
    in_use: &[(u64, u64)],
) -> ! {
    if let Some(c) = con {
        let mut range = |what: &[u8], (start, end): (u64, u64)| {
            c.write(what);
            c.hex(start);
            c.write(b" to ");
            c.hex(end);
            c.write(b"\n");
        };
        range(b"execute window ", window.unwrap_or_default());
        for &(at, len) in in_use {
            range(b"  in use ", (at, at.saturating_add(len)));
        }
        c.write(b"the kernel spans ");
        c.hex(layout.footprint);
        c.write(b" from a 2 MiB block\n");
    }
    stop(con, Stop::NoWindowRoom)
}
