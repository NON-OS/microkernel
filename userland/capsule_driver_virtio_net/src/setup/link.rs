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

//! Whether the link is up: always, unless the device reports a status.

use super::link_said::Link;
use crate::constants::VIRTIO_NET_S_LINK_UP;
use crate::setup::Driver;

/// What the status field of a device no longer on the bus reads: a read the
/// PCIe link has nowhere to send completes as all ones.
const GONE: u16 = u16::MAX;

impl Driver {
    /// The device's word on the link when it reports link status; up
    /// otherwise, as the specification has a driver assume.
    pub fn link_up(&self) -> bool {
        self.link() == Link::Up
    }

    /// The link, and whether the device is still there to say it: a status
    /// of all ones, LINK_UP among them, is a device pulled out.
    pub fn link(&self) -> Link {
        if !self.status_supported {
            return Link::Up;
        }
        match self.transport.config_r16(self.net_status_offset) {
            GONE => Link::Gone,
            s if s & VIRTIO_NET_S_LINK_UP != 0 => Link::Up,
            _ => Link::Down,
        }
    }
}
