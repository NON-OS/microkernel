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

//! `with_iface`: runs a closure on the interface, socket set and NIC while a stack exists.

use smoltcp::iface::{Interface, SocketSet};

use crate::device::NicDevice;
use crate::state::globals::NET;

/// Run a device operation only while a physical link is attached.
pub fn with_iface<R>(
    f: impl FnOnce(&mut Interface, &mut SocketSet<'static>, &mut NicDevice) -> R,
) -> Option<R> {
    let mut guard = NET.lock();
    let state = guard.as_mut()?;
    let link = state.link.as_mut()?;
    Some(f(&mut link.iface, &mut state.sockets, &mut link.device))
}

/// Run a local socket operation, including before a link is available.
pub fn with_sockets<R>(f: impl FnOnce(&mut SocketSet<'static>) -> R) -> R {
    let mut guard = NET.lock();
    let state = guard.get_or_insert_with(super::types::NetState::offline);
    f(&mut state.sockets)
}
