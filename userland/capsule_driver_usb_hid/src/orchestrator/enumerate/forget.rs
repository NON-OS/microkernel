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

//! A root port whose device is gone. Its tries start again, so whatever is
//! plugged in next is looked at, and the slot of a device bound there is
//! given back: left addressed, the port stayed claimed in the controller
//! driver and the next device on it was never addressed. A virtual port
//! (a device below a hub) is forgotten the same way when it reads
//! disconnected; giving its slot back lets the host drop it.

use crate::xhci::disable_slot;

use super::devices::Devices;
use super::drop_port::drop_port;
use super::gone_line::gone_line;
use super::say_port::say_port;

pub(super) fn forget(xhci_port: u32, port: u8, tried: &mut u8, devs: &mut Devices) {
    *tried = 0;
    let slots = drop_port(&mut devs.eps, port, &mut devs.leaving);
    for &slot in &slots {
        disable_slot(xhci_port, slot);
    }
    if !slots.is_empty() {
        say_port(port, gone_line(port));
    }
}

/// A device on root `port` that a read had no answer for: forgotten as one
/// gone, so the next look binds it afresh, on a slot it is given anew.
pub fn take_afresh(
    xhci_port: u32,
    port: u8,
    roots: &mut super::root_ports::RootPorts,
    devs: &mut Devices,
) {
    forget(xhci_port, port, &mut roots.tries[usize::from(port)], devs);
}
