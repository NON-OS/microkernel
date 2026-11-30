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

//! The lab: the lab card's own address and the networks a packet may go
//! to, as the lab kernel was built with them (NONOS_LAB_ADDR,
//! NONOS_LAB_NETS), handed to net.raw as its two arguments at spawn. Arguments
//! that do not read as a lab are no lab, and net.raw opens nothing. Pure:
//! net_raw_proofs mounts this file.

mod text;

pub use text::{addr, net};

use nonos_raw_packet::cidr::Cidr;

/// The most lab networks.
pub const MAX_NETS: usize = 4;

/// The lab, parsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub addr: [u8; 4],
    pub nets: [Option<Cidr>; MAX_NETS],
    pub count: usize,
}

impl Config {
    pub fn nets(&self) -> impl Iterator<Item = Cidr> + '_ {
        self.nets[..self.count].iter().flatten().copied()
    }
}

/// The lab, from the two settings, or None unless both are given and
/// whole: an address, and one to MAX_NETS comma-separated networks, the
/// address inside one of them.
pub fn parse(address: Option<&str>, networks: Option<&str>) -> Option<Config> {
    let addr = addr(address?)?;
    let mut nets = [None; MAX_NETS];
    let mut count = 0;
    for part in networks?.split(',') {
        *nets.get_mut(count)? = Some(net(part)?);
        count += 1;
    }
    let config = Config { addr, nets, count };
    (count > 0 && config.nets().any(|n| n.contains(addr))).then_some(config)
}

/// The lab named by a spawn's arguments, NUL-separated as the kernel hands
/// them over: exactly two, the address then the networks.
pub fn from_args(raw: &[u8]) -> Option<Config> {
    let raw = raw.strip_suffix(&[0]).unwrap_or(raw);
    let mut args = raw.split(|b| *b == 0).map(core::str::from_utf8);
    let (Some(Ok(address)), Some(Ok(networks)), None) = (args.next(), args.next(), args.next())
    else {
        return None;
    };
    parse(Some(address), Some(networks))
}
