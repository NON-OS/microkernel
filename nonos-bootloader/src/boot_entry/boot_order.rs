// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! BootOrder and Boot#### names (UEFI 2.10, 3.3). BootOrder is a list of
//! little-endian u16 option numbers; Boot#### names an option by four upper
//! case hex digits. Pure, so the host proofs mount this file as it is.

use alloc::vec::Vec;

/// The option numbers of a BootOrder value; a trailing odd byte is ignored.
pub fn parse(bytes: &[u8]) -> Vec<u16> {
    bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect()
}

/// The BootOrder value for `order`.
pub fn bytes(order: &[u16]) -> Vec<u8> {
    order.iter().flat_map(|n| n.to_le_bytes()).collect()
}

/// `order` with `number` first and every other option where it was, so the
/// option appears once whatever the order held before.
pub fn prepend(order: &[u16], number: u16) -> Vec<u16> {
    let mut out = Vec::with_capacity(order.len() + 1);
    out.push(number);
    out.extend(order.iter().copied().filter(|&n| n != number));
    out
}

/// The lowest option number no existing option uses, `None` when all 65536
/// are taken.
pub fn free_number(used: &[u16]) -> Option<u16> {
    let mut taken = alloc::vec![0u64; 1024];
    for &n in used {
        taken[usize::from(n) / 64] |= 1 << (n % 64);
    }
    let (word, bits) = taken.iter().enumerate().find(|(_, bits)| **bits != u64::MAX)?;
    u16::try_from(word * 64 + bits.trailing_ones() as usize).ok()
}

/// The variable name of option `number`, "Boot####" and its NUL, as UCS-2.
pub fn boot_name(number: u16) -> [u16; 9] {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut name = [0u16; 9];
    for (slot, ch) in name.iter_mut().zip(b"Boot") {
        *slot = u16::from(*ch);
    }
    for i in 0..4 {
        let nibble = (number >> (12 - 4 * i)) & 0xF;
        name[4 + i] = u16::from(HEX[usize::from(nibble)]);
    }
    name
}

/// The option number a variable name holds, when it is exactly "Boot####"
/// with upper case hex digits.
pub fn boot_number(name: &[u16]) -> Option<u16> {
    let name = name.strip_suffix(&[0]).unwrap_or(name);
    if name.len() != 8 || name[..4].iter().copied().ne(b"Boot".iter().map(|&c| u16::from(c))) {
        return None;
    }
    name[4..].iter().try_fold(0u16, |acc, &unit| {
        let digit = match unit {
            0x30..=0x39 => unit - 0x30,
            0x41..=0x46 => unit - 0x41 + 10,
            _ => return None,
        };
        Some(acc << 4 | digit)
    })
}
