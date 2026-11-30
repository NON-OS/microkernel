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
//! Raw packets for net.raw, read strictly: every reader returns `Bad` on
//! IPv4 networks as an address and a prefix length.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cidr {
    pub addr: [u8; 4],
    pub prefix: u8,
}

impl Cidr {
    /// A network; None for a prefix over 32 or host bits set.
    pub fn new(addr: [u8; 4], prefix: u8) -> Option<Cidr> {
        let c = Cidr { addr, prefix };
        (prefix <= 32 && u32::from_be_bytes(addr) & !c.mask() == 0).then_some(c)
    }

    fn mask(&self) -> u32 {
        if self.prefix == 0 {
            0
        } else {
            u32::MAX << (32 - u32::from(self.prefix))
        }
    }

    pub fn contains(&self, ip: [u8; 4]) -> bool {
        u32::from_be_bytes(ip) & self.mask() == u32::from_be_bytes(self.addr)
    }

    /// The network's broadcast address (all host bits set).
    pub fn broadcast(&self) -> [u8; 4] {
        (u32::from_be_bytes(self.addr) | !self.mask()).to_be_bytes()
    }
}
