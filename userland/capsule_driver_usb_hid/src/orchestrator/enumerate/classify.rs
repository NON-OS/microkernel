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

//! Reading an addressed device's configuration and binding its HID
//! interfaces. An interface is bound only with state that reads its
//! reports; a device with none is no HID device here. A hub is
//! driver.usb_hub0's: its slot is given back, and the devices below it come
//! back as virtual ports this driver claims as it claims root ports.

use alloc::vec::Vec;

use crate::descriptors::{configuration_value, hid_bindings, is_hub};
use crate::orchestrator::place::Place;
use crate::xhci::{claim_interface, control_transfer, Setup, MAX_DESCRIPTOR_LEN};

use super::super::binding::configure_binding;
use super::super::device_for::device_for;
use super::devices::Devices;
use super::read_configuration::read_configuration;
use super::say_port::say_port;
use super::types::Outcome;

const SET_CONFIGURATION: u8 = 0x09;

/// A configuration descriptor whose lengths do not hold together: refused
/// whole, so no endpoint is read from past its records.
const MALFORMED: &[u8] = b"its configuration descriptor is malformed; the device is not used";

/// Bind `slot`'s HID interfaces, at `place`, onto `devs`.
pub(super) fn classify(xhci_port: u32, slot: u8, place: Place, devs: &mut Devices) -> Outcome {
    let mut desc = [0u8; MAX_DESCRIPTOR_LEN];
    let Some(len) = read_configuration(xhci_port, slot, &mut desc) else {
        return Outcome::Failed;
    };
    let raw = &desc[..len];
    let bindings = match hid_bindings(raw) {
        _ if is_hub(raw) => return Outcome::NotHid,
        Ok(b) if !b.is_empty() => b,
        Err(()) => {
            say_port(place.root_port, MALFORMED);
            return Outcome::NotHid;
        }
        Ok(_) => return Outcome::NotHid,
    };
    let value = configuration_value(raw).unwrap_or(1) as u16;
    let setup = Setup::new(0x00, SET_CONFIGURATION, value, 0, 0);
    if control_transfer(xhci_port, slot, setup, &mut []).is_err() {
        return Outcome::Failed;
    }
    // The report descriptors are read once the configuration is set.
    let found: Vec<_> =
        bindings.into_iter().filter_map(|b| device_for(xhci_port, slot, b)).collect();
    if found.is_empty() {
        return Outcome::NotHid;
    }
    for (binding, dev) in found {
        let before = devs.eps.len();
        configure_binding(xhci_port, slot, place, binding, dev, &mut devs.eps);
        if devs.eps.len() > before {
            claim_interface(xhci_port, slot, place.root_port, binding.interface_number);
        }
    }
    Outcome::Bound
}
