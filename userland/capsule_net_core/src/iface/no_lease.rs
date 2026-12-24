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

//! Says on the log when the bound interface has gone NO_LEASE_SAY_MS without
//! a DHCP lease, and backs the DHCP client's DISCOVERs off while none comes
//! (dhcp/backoff.rs).

use nonos_libc::{mk_uptime_ms, slice::bytes::debug_line};
use spin::Mutex;

use smoltcp::socket::dhcpv4;

use crate::iface::dhcp::backoff::{self, Backoff};
use crate::iface::lease_wait::LeaseWait;
use crate::{setup, state};

static WAIT: Mutex<LeaseWait> = Mutex::new(LeaseWait::new());
static BACKOFF: Mutex<Backoff> = Mutex::new(Backoff::new());

/// Whether the bound interface has gone NO_LEASE_SAY_MS without a lease.
pub fn overdue() -> bool {
    WAIT.lock().overdue(mk_uptime_ms(), setup::bound_port())
}

pub fn check() {
    let leased = state::lease().is_some_and(|l| l.bound);
    let (now, port) = (mk_uptime_ms(), setup::bound_port());
    let mut wait = WAIT.lock();
    if wait.observe(now, port, leased) {
        let line = b"[NET-CORE] dhcp: no lease 15 s after the link came up\n";
        debug_line(line.as_ref());
    }
    let waited = wait.waited(now, port);
    drop(wait);
    // Given on every check, so a client built anew for the same link has it.
    let secs = waited.map_or(10, backoff::discover_secs);
    let _ = state::with_dhcp_and_dns_slot(|_, sockets, dhcp, _| {
        backoff::apply(sockets.get_mut::<dhcpv4::Socket>(dhcp), secs);
    });
    if let Some(line) = BACKOFF.lock().step(waited).and_then(backoff::line) {
        debug_line(line.as_ref());
    }
}
