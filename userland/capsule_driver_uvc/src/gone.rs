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
//! A camera gone from its port, root or virtual: its stream stopped (the
//! compositor told), its slot given back and its port free for the
//! search again.

use nonos_usbnet::say::say;
use nonos_usbnet::scan::Scanner;
use nonos_usbnet::xhci::{connected_ports, disable_slot};

use crate::device::Dev;
use crate::ops::alive;
use crate::stream::{lose, stop};

pub fn gone(d: &Dev) -> bool {
    let Some(b) = d.bound.as_ref() else { return false };
    connected_ports(b.xhci).is_ok_and(|ps| !ps.iter().any(|p| p.id == b.port))
}

pub fn give_back(d: &mut Dev, scanner: &mut Scanner) {
    lose(d, b"camera unplugged mid-stream; its stream is stopped");
    if let Some(b) = d.bound.take() {
        say(b"uvc", &[b"camera unplugged, given back"]);
        disable_slot(b.xhci, b.slot);
        scanner.lost(b.xhci, b.port);
    }
}

/// The stream's client gone (the kernel says so): the stream stopped and
/// the indicator taken down, so the next client is not turned away.
pub fn reap(d: &mut Dev) {
    if d.session.reap(alive) {
        say(b"uvc", &[b"the stream's client is gone, stream stopped"]);
        stop(d);
    }
}
