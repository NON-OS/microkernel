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

//! A device that can be pulled out part way through enumeration: every
//! controller call the enumeration makes is a step, and from the step the
//! test names on, the device is gone. The slots enabled and given back are
//! kept, so a test sees a slot given back twice, or one never enabled.

use std::cell::RefCell;

use super::XhciClientError;

/// The controller answers a call on a device that is no longer there.
const E_NODEV: i32 = -19;

#[derive(Default)]
pub struct Plug {
    pub armed: bool,
    /// Each root port and whether a device is in it.
    pub ports: Vec<(u8, bool)>,
    /// The port the device being enumerated is in.
    pub at: u8,
    /// The step the device is pulled at, counted from 1.
    pub pull_at: Option<usize>,
    pub steps: usize,
    /// The address call answers busy, as when another driver holds the port.
    pub busy: bool,
    pub live: Vec<u8>,
    pub given_back: Vec<u8>,
    /// A slot given back that was not enabled.
    pub strays: Vec<u8>,
    pub next_slot: u8,
}

thread_local! {
    static PLUG: RefCell<Plug> = RefCell::new(Plug::default());
}

pub fn arm(ports: &[u8]) {
    PLUG.with(|p| {
        *p.borrow_mut() = Plug {
            armed: true,
            ports: ports.iter().map(|&n| (n, true)).collect(),
            next_slot: 1,
            ..Plug::default()
        }
    });
}

pub fn with<R>(f: impl FnOnce(&mut Plug) -> R) -> R {
    PLUG.with(|p| f(&mut p.borrow_mut()))
}

pub fn set_port(port: u8, plugged: bool) {
    with(|p| p.ports.iter_mut().filter(|e| e.0 == port).for_each(|e| e.1 = plugged));
}

/// One controller call on the device in `at`: fails once it is pulled.
pub fn step() -> Result<(), XhciClientError> {
    with(|p| {
        p.steps += 1;
        if p.pull_at.is_some_and(|n| p.steps >= n) {
            let at = p.at;
            p.ports.iter_mut().filter(|e| e.0 == at).for_each(|e| e.1 = false);
        }
        let here = p.ports.iter().any(|e| e.0 == p.at && e.1);
        if here {
            Ok(())
        } else {
            Err(XhciClientError::Status(E_NODEV))
        }
    })
}

pub(super) fn enable_slot() -> Option<Result<u8, XhciClientError>> {
    if !with(|p| p.armed) {
        return None;
    }
    Some(step().map(|()| {
        with(|p| {
            // A controller never hands out a slot that is in use.
            while p.live.contains(&p.next_slot) {
                p.next_slot = p.next_slot.wrapping_add(1).max(1);
            }
            let slot = p.next_slot;
            p.next_slot = p.next_slot.wrapping_add(1).max(1);
            p.live.push(slot);
            slot
        })
    }))
}

pub(super) fn disable_slot(slot: u8) -> bool {
    with(|p| {
        if !p.armed {
            return false;
        }
        match p.live.iter().position(|&s| s == slot) {
            Some(i) => {
                p.live.remove(i);
                p.given_back.push(slot);
            }
            None => p.strays.push(slot),
        }
        true
    })
}

#[derive(Clone, Copy, Debug)]
pub struct AddressedDevice {
    pub slot_id: u8,
    pub port_id: u8,
    pub speed: u8,
    pub max_packet_size: u16,
}

pub fn address_device(
    _xhci_port: u32,
    slot: u8,
    port: u8,
) -> Result<AddressedDevice, XhciClientError> {
    if with(|p| p.busy) {
        return Err(XhciClientError::Busy);
    }
    step()?;
    Ok(AddressedDevice { slot_id: slot, port_id: port, speed: 3, max_packet_size: 64 })
}

#[derive(Clone, Copy, Debug)]
pub struct PortSnapshot {
    pub port_id: u8,
    pub owner: u8,
    pub portsc_raw: u32,
}

pub fn port_status(_xhci_port: u32, out: &mut [PortSnapshot]) -> Result<usize, XhciClientError> {
    let ports = with(|p| p.ports.clone());
    for (slot, &(port_id, plugged)) in out.iter_mut().zip(&ports) {
        *slot = PortSnapshot { port_id, owner: 0, portsc_raw: u32::from(plugged) };
    }
    Ok(ports.len().min(out.len()))
}
