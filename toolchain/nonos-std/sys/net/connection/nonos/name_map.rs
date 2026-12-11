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

// The addresses this process hands out for names off Direct. While the
// the chosen network of the person is Tor or Nym, net.dns resolves nothing in the
// clear (E_NOT_DIRECT), so a lookup answers each name with an address of
// its own in 240.0.0.0/8, which RFC 1112 reserves and no network routes. A
// connect to such an address is sent to net.sockets by the name it stands
// for (OP_CONNECT_HOST), and the exit resolves the name. The table only
// grows: a name keeps its address for the life of the process and an
// address never stands for a second name (abi/services.toml,
// [sockets.route]). Nothing here touches the system, so the host proofs
// mount this file as it is.

use crate::collections::BTreeMap;
use crate::string::String;
use crate::vec::Vec;

/// The first octet of every address handed out: 240.0.0.0/8.
pub const FIRST_OCTET: u8 = 240;

/// The most names one process maps: 2^24 - 1 addresses, 240.0.0.1 onward.
pub const NAMES_MAX: usize = (1 << 24) - 1;

/// The address of the `index`th name: 240.0.0.1 for the first.
pub fn address_of(index: usize) -> [u8; 4] {
    let n = (index + 1) as u32;
    [FIRST_OCTET, (n >> 16) as u8, (n >> 8) as u8, n as u8]
}

/// The index an address stands for, or None outside the range or at
/// 240.0.0.0, which stands for no name.
pub fn index_of(ip: [u8; 4]) -> Option<usize> {
    if ip[0] != FIRST_OCTET {
        return None;
    }
    let n = u32::from_be_bytes([0, ip[1], ip[2], ip[3]]) as usize;
    n.checked_sub(1)
}

#[derive(Default)]
pub struct NameMap {
    /// The names in the order they were given addresses.
    names: Vec<String>,
    /// Each name, lowercased, to its index in `names`.
    index: BTreeMap<String, usize>,
}

impl NameMap {
    pub const fn new() -> NameMap {
        NameMap { names: Vec::new(), index: BTreeMap::new() }
    }

    /// The address for `name`, the one it was given before if any; None once
    /// the range is spent. Names are compared without regard to ASCII case
    /// or a trailing dot, as DNS compares them.
    pub fn map(&mut self, name: &str) -> Option<[u8; 4]> {
        let name = name.trim_end_matches('.');
        let key = name.to_ascii_lowercase();
        if let Some(&i) = self.index.get(&key) {
            return Some(address_of(i));
        }
        if self.names.len() >= NAMES_MAX {
            return None;
        }
        self.index.insert(key, self.names.len());
        self.names.push(String::from(name));
        Some(address_of(self.names.len() - 1))
    }

    /// The name `ip` stands for, if this process handed it out.
    pub fn name(&self, ip: [u8; 4]) -> Option<&str> {
        index_of(ip).and_then(|i| self.names.get(i)).map(String::as_str)
    }
}
