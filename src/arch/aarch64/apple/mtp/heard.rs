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

//! Says an event of MTP on the console: how often (dchid_heard.rs) is
//! bounded, and no byte of a report of a device is ever in it.

use super::super::dchid_start::Action;
use crate::sys::serial::Line;

pub(super) fn say(action: Action) {
    let Action::Say(n) = action else { return };
    let mut l = Line::new();
    l.str(b"[MTP] event kind=").hex(u64::from(n.kind));
    if let Some(iface) = n.iface {
        l.str(b" iface=").dec(u64::from(iface));
    }
    if let Some(name) = n.name {
        l.str(b" name=").str(&name[..name.iter().position(|&b| b == 0).unwrap_or(8)]);
    }
    if let Some(status) = n.status {
        l.str(b" status=").hex(u64::from(status));
    }
    l.str(if n.dropped { b" dropped=" } else { b" count=" }).dec(u64::from(n.count));
    l.end();
}
