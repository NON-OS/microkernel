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

//! `capabilities`: what smoltcp is told about the NIC, an Ethernet medium with
//! an MTU of 1514 bytes.

use smoltcp::phy::{DeviceCapabilities, Medium};

pub fn capabilities() -> DeviceCapabilities {
    let mut c = DeviceCapabilities::default();
    c.max_transmission_unit = 1514;
    c.medium = Medium::Ethernet;
    c
}
