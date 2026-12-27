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

//! What trying one port came to.

use crate::descriptors::HidKind;
use crate::hid::Device;
use crate::orchestrator::poll::Pace;

/// What trying one port came to.
pub enum Outcome {
    Bound,
    /// Not a HID device, or none whose reports this driver reads; its slot
    /// was given back.
    NotHid,
    /// Another class driver is addressing the port.
    Busy,
    Failed,
}

pub struct HidEndpoint {
    pub port: u32,
    /// The port the device is on, so its endpoints go when it leaves.
    pub root_port: u8,
    pub slot: u8,
    /// The interface's number, which a class request to it names.
    pub iface: u8,
    pub dci: u8,
    pub kind: HidKind,
    pub max_packet: u16,
    /// The interface's own keys, buttons, pad state and repeat.
    pub dev: Device,
    /// When the poll loop next asks for its report.
    pub pace: Pace,
    /// The Caps Lock light last sent to a keyboard, 1 lit: dark at bind,
    /// as a keyboard comes out of its port reset.
    pub lit: u8,
}
