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

//! The local link rule. The Mesh speaks to one machine, on the same
//! link, and to no other: an address must be link-local (fe80::/10, or
//! 169.254.0.0/16), which no router forwards, and a packet must arrive
//! with the hop limit it was sent with, 255, which a packet that crossed
//! a router cannot have (the rule of RFC 5082). The first machine a door
//! admits is the only one it admits after.

use crate::MeshError;

/// The hop limit every Mesh packet is sent with and must arrive with.
pub const HOPS: u8 = 255;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Addr {
    V4([u8; 4]),
    V6([u8; 16]),
}

impl Addr {
    /// Whether the address is one no router forwards.
    pub fn link_local(&self) -> bool {
        match self {
            Addr::V4(a) => a[0] == 169 && a[1] == 254,
            Addr::V6(a) => a[0] == 0xfe && a[1] & 0xc0 == 0x80,
        }
    }
}

/// How a packet arrived: who sent it, and its hop limit on arrival.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub from: Addr,
    pub hops: u8,
}

/// What every packet passes before a byte of it is read.
#[derive(Default)]
pub struct Door {
    peer: Option<Addr>,
}

impl Door {
    pub fn admit(&mut self, seen: &Seen) -> Result<(), MeshError> {
        if !seen.from.link_local() || seen.hops != HOPS {
            return Err(MeshError::OffLink);
        }
        match self.peer {
            Some(peer) if peer != seen.from => Err(MeshError::Other),
            _ => {
                self.peer = Some(seen.from);
                Ok(())
            }
        }
    }

    /// The machine the door admits, once it has admitted one.
    pub fn peer(&self) -> Option<Addr> {
        self.peer
    }
}
