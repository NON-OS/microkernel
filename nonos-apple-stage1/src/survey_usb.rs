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

//! Whether the USB-C ports are those docs/apple/usb-ports.md describes
//! (adt_usb.rs), said on the console so the panel of a boot records it,
//! with the three windows no copy of the tree on file has, and whether the
//! DART in front of each is the one known (adt_usb_dart.rs). No register of
//! a port is touched, and nothing of it is handed to the kernel yet.

use crate::adt::Adt;
use crate::adt_usb::{find, UsbError, DRD_LISTS, NODES, PHY_LISTS};
use crate::adt_usb_dart::{self, UsbDartError, STREAM};
use crate::fbcon::Console;

pub fn say(c: &mut Console<'_>, adt: &Adt<'_>) {
    for port in 0..NODES.len() {
        c.write(b"USB-C port ");
        c.dec(port as u64);
        match find(adt, port) {
            None => c.write(b" not in the tree"),
            Some(Ok(p)) => {
                c.write(b" as known, lists ");
                c.dec(p.lists as u64);
                c.write(b" of ");
                c.dec((PHY_LISTS.len() + DRD_LISTS.len()) as u64);
                c.write(b", windows");
                for (base, len) in p.rest {
                    c.write(b" ");
                    c.hex(base);
                    c.write(b"+");
                    c.hex(len);
                }
            }
            Some(Err(e)) => {
                c.write(b" refused: ");
                c.write(rule(e));
                if let UsbError::Window(n) | UsbError::List(n) = e {
                    c.write(b" ");
                    c.dec(n as u64);
                }
            }
        }
        c.write(b"\n");
        dart(c, adt, port);
    }
}

/// The DART of port `port`, on a line of its own.
fn dart(c: &mut Console<'_>, adt: &Adt<'_>, port: usize) {
    let Some(found) = adt_usb_dart::find(adt, port) else { return };
    c.write(b"USB-C port ");
    c.dec(port as u64);
    match found {
        Ok(_) => {
            c.write(b" behind two DARTs as known, stream ");
            c.dec(u64::from(STREAM));
        }
        Err(e) => {
            c.write(b" gets no DMA: ");
            c.write(dart_rule(e));
        }
    }
    c.write(b"\n");
}

/// What of the DART is not as known, in words.
fn dart_rule(e: UsbDartError) -> &'static [u8] {
    match e {
        UsbDartError::Mapper => b"no DART has its mapper",
        UsbDartError::Shared => b"two DARTs have its mapper",
        UsbDartError::Instance => b"a DART of other windows",
        UsbDartError::Adt(_) => b"a DART the ADT reader refuses",
        UsbDartError::Window(_) => b"a DART elsewhere",
        UsbDartError::Stream(_) => b"another stream",
    }
}

/// The rule the nodes break, in words.
fn rule(e: UsbError) -> &'static [u8] {
    match e {
        UsbError::Kind => b"not the PHY and controller of a t8142",
        UsbError::Adt(_) => b"a window the ADT reader refuses",
        UsbError::Window(_) => b"another window",
        UsbError::List(_) => b"a list out of form",
    }
}
