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

//! `with_dhcp_and_dns_slot`: runs a closure on the interface, sockets, DHCP
//! handle and DNS slots while a stack exists.

use smoltcp::iface::{Interface, SocketHandle, SocketSet};

use crate::state::globals::NET;
use crate::state::types::DnsSockets;

pub fn with_dhcp_and_dns_slot<R>(
    f: impl FnOnce(&mut Interface, &mut SocketSet<'static>, SocketHandle, &mut DnsSockets) -> R,
) -> Option<R> {
    let mut guard = NET.lock();
    let state = guard.as_mut()?;
    let link = state.link.as_mut()?;
    Some(f(&mut link.iface, &mut state.sockets, link.dhcp_handle, &mut link.dns))
}
