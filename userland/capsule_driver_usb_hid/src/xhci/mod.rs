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

mod call;
#[path = "../../../nonos_usbnet/src/hosts.rs"]
mod hosts;
mod lookup;
mod ops;
mod seq;
#[path = "../../../../src/services/registry/usb_hosts.rs"]
mod usb_hosts;
mod wire;

pub use call::{missed, XhciClientError};
pub use hosts::Hosts;
pub use lookup::{host, hosts};
pub use ops::{
    address_device, alloc_transfer_ring, claim_interface, control_out, control_transfer,
    disable_slot, enable_slot, get_config_descriptor, interrupt_in, port_status, PortSnapshot,
    Setup, MAX_DESCRIPTOR_LEN,
};
