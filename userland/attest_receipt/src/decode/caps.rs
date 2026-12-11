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

//! Capability masks by name, using the table of the kernel.

use crate::kernel::capability::Capability;

/// Names every bit the mask grants, in ascending bit order, each read
/// through the kernel `from_bit` as its `bits_to_caps` reads a token word.
///
/// Bits this build does not define are reported, not dropped. An unrecognised
/// grant is the one a reader most needs to see.
pub fn capability_names(mask: u64) -> Vec<String> {
    let mut out = Vec::new();
    let mut unknown = 0u64;
    for i in 0..64 {
        let bit = mask & (1u64 << i);
        if bit == 0 {
            continue;
        }
        match Capability::from_bit(bit) {
            Some(c) => out.push(c.as_str().to_string()),
            None => unknown |= bit,
        }
    }
    if unknown != 0 {
        out.push(format!("unrecognised bits {unknown:#x}"));
    }
    out
}

/// Whether the mask lets the capsule open a socket.
pub fn reaches_network(mask: u64) -> bool {
    mask & Capability::Network.bit() != 0
}
