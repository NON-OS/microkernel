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

//! A bound interface set up: SET_IDLE(0) for a keyboard, a transfer ring
//! for its interrupt IN endpoint, and the endpoint kept to be polled.

use alloc::vec::Vec;

use crate::descriptors::{HidBinding, HidKind};
use crate::hid::Device;
use crate::orchestrator::place::Place;
use crate::xhci::{alloc_transfer_ring, control_transfer, Setup};

use super::enumerate::HidEndpoint;
use super::poll::{period_ms, Pace};

const SET_IDLE: u8 = 0x0A;

pub fn configure_binding(
    xhci_port: u32,
    slot: u8,
    place: Place,
    binding: HidBinding,
    dev: Device,
    out: &mut Vec<HidEndpoint>,
) {
    let iface = binding.interface_number as u16;
    let mut dummy = [0u8; 0];
    // A boot interface is in boot protocol already (`device_for`).
    if binding.kind == HidKind::Keyboard {
        // SET_IDLE(0): report on change only (HID 1.11, 7.2.4, as recalled).
        // Held keys repeat from here, so the default 500 ms resend is noise;
        // many devices STALL the request, which is fine.
        let setup = Setup::new(0x21, SET_IDLE, 0, iface, 0);
        let _ = control_transfer(xhci_port, slot, setup, &mut dummy);
    }
    let Ok(dci) = alloc_transfer_ring(
        xhci_port,
        slot,
        binding.endpoint_address,
        binding.max_packet_size,
        binding.interval,
    ) else {
        return;
    };
    out.push(HidEndpoint {
        port: xhci_port,
        root_port: place.root_port,
        slot,
        iface: binding.interface_number,
        dci,
        kind: binding.kind,
        max_packet: binding.max_packet_size,
        dev,
        pace: Pace::new(period_ms(place.speed, binding.interval)),
        lit: 0,
    });
}
