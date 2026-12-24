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

//! Install the first link into the existing socket set and retire a replaced link.

use core::sync::atomic::{AtomicU32, Ordering};
use smoltcp::iface::Interface;

use super::globals::NET;
use super::types::{Link, NetState, DNS_SERVERS};
use crate::device::NicDevice;
use crate::iface::dhcp;

static GENERATION: AtomicU32 = AtomicU32::new(0);

/// Identify the socket set in use by an outstanding DNS lookup.
pub fn generation() -> u32 {
    GENERATION.load(Ordering::Acquire)
}

/// Attach the first link without disturbing local ports. Replace all handles
/// when switching from one network link to another.
pub fn store((iface, device): (Interface, NicDevice)) {
    let mut guard = NET.lock();
    let state = guard.get_or_insert_with(NetState::offline);
    let replaced = state.link.is_some();
    if replaced {
        super::orphans::forget_all();
        crate::handles::forget_all();
        crate::listeners::forget_all();
        crate::udp_ports::forget_all();
        *state = NetState::offline();
    }
    let dhcp_handle = dhcp::create(&mut state.sockets);
    state.link = Some(Link { iface, device, dhcp_handle, dns: [None; DNS_SERVERS] });
    GENERATION.fetch_add(1, Ordering::AcqRel);
    drop(guard);
    // The lease was the old link's: shown until the new one leases, the
    // address and router of another network read as connected.
    if replaced {
        super::set_lease(None);
    }
}
