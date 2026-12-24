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

//! The link state the console last heard. net_core asks for the link every
//! second (OP_LINK_STATUS), and nothing said when it changed: a link the
//! host took down showed on the console only as `[NET-CORE] link down on
//! the bound interface`, naming no card. The first state read, and each one
//! that differs from the one last said, is said once.

/// The link as the device's status field shows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Link {
    Up,
    Down,
    /// The field reads all ones: the device is gone from the bus.
    Gone,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct LinkSaid(Option<Link>);

impl LinkSaid {
    pub const fn new() -> Self {
        Self(None)
    }

    /// The console line the link read now calls for: none when that is
    /// the state last said.
    pub fn line(&mut self, link: Link) -> Option<&'static [u8]> {
        if self.0 == Some(link) {
            return None;
        }
        self.0 = Some(link);
        Some(match link {
            Link::Up => UP,
            Link::Down => DOWN,
            Link::Gone => GONE,
        })
    }
}

const UP: &[u8] = b"virtio-net: link up\n";
const DOWN: &[u8] = b"virtio-net: link down: the host reports no link on this network device\n";
const GONE: &[u8] =
    b"virtio-net: link down: the device does not answer, its status reads as one pulled out does\n";
