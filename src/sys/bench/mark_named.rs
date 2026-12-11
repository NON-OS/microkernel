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

//! `mark_named`: writes a `[BENCH]` serial line with uptime, an event and a
//! name suffix, as one write.

pub fn mark_named(event: &[u8], name: &[u8]) {
    // One write, so the line of another CPU never lands inside it.
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[BENCH] ").dec(crate::sys::timer::uptime_ms()).str(b" ").str(event);
    l.str(b":").str(name).end();
}
