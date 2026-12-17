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

//! Where Vyper 0.4 keeps a value, so a proof can be asked for the right
//! slot. A HashMap at slot `s` keeps the value of `key` at keccak-256 of
//! `s ‖ key`, slot first; a HashMap inside it keeps its values the same
//! way from that slot; a struct takes one slot per member, in order, from
//! there. Checked on an EVM: tests/slots.rs.

use crate::keccak::keccak;

/// The slot of `key` in the Vyper HashMap declared at `slot`.
pub fn vyper_slot(slot: u64, key: &[u8; 32]) -> [u8; 32] {
    let mut word = [0u8; 32];
    if let Some(low) = word.get_mut(24..) {
        low.copy_from_slice(&slot.to_be_bytes());
    }
    nested_slot(&word, key)
}

/// The slot of `key` in a HashMap that is itself the value at slot `base`.
pub fn nested_slot(base: &[u8; 32], key: &[u8; 32]) -> [u8; 32] {
    let mut pre = [0u8; 64];
    let (head, tail) = pre.split_at_mut(32);
    head.copy_from_slice(base);
    tail.copy_from_slice(key);
    keccak(&pre)
}

/// An address as a HashMap key: left-padded to a word.
pub fn address_key(address: &[u8; 20]) -> [u8; 32] {
    let mut key = [0u8; 32];
    if let Some(low) = key.get_mut(12..) {
        low.copy_from_slice(address);
    }
    key
}

/// The slot `n` after `base`, where member `n` of a struct sits. Slot
/// numbers wrap at 2^256, as the EVM adds them.
pub fn slot_after(base: &[u8; 32], n: u8) -> [u8; 32] {
    let mut out = *base;
    let mut carry = u16::from(n);
    for byte in out.iter_mut().rev() {
        let sum = u16::from(*byte).wrapping_add(carry);
        *byte = sum.to_le_bytes()[0];
        carry = sum >> 8;
        if carry == 0 {
            break;
        }
    }
    out
}
