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

//! `pump`: one stack poll inside the poll window (held TX frames first, then
//! smoltcp, listeners and reaping), followed by DHCP events and the no-lease check.

use nonos_libc::mk_time_millis;
use smoltcp::time::Instant;

use crate::device::poll_window;
use crate::iface::{dhcp, no_lease};
use crate::state;

pub fn pump() {
    poll_window::open_poll();
    crate::device::rx_batch::begin_poll();
    state::with_iface(|iface, sockets, device| {
        /* What the last poll could not send goes before anything new. */
        crate::device::tx_hold::flush(device.port);
        let now = Instant::from_millis(mk_time_millis());
        iface.poll(now, device, sockets);
        crate::listeners::arm(sockets);
        state::reap(sockets);
    });
    poll_window::close_poll();
    dhcp::poll_event();
    no_lease::check();
}
