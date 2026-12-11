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

//! An ERC-20 `transfer(address,uint256)` call, read from a transaction
//! data: the only call the payment of an agent may be.

/// `transfer(address,uint256)` selector.
pub const TRANSFER: [u8; 4] = [0xa9, 0x05, 0x9c, 0xbb];

/// The recipient and amount of a transfer call, or `None` for any data that
/// is not exactly one: another selector, an address word with high bytes
/// set, an amount past u128, or a byte too many or too few.
pub fn transfer(data: &[u8]) -> Option<([u8; 20], u128)> {
    if data.len() != 4 + 32 + 32 || data[..4] != TRANSFER {
        return None;
    }
    let (to_word, amount_word) = (&data[4..36], &data[36..68]);
    if to_word[..12].iter().any(|b| *b != 0) || amount_word[..16].iter().any(|b| *b != 0) {
        return None;
    }
    let mut to = [0u8; 20];
    to.copy_from_slice(&to_word[12..]);
    let mut amount = [0u8; 16];
    amount.copy_from_slice(&amount_word[16..]);
    Some((to, u128::from_be_bytes(amount)))
}

/// The data of a transfer of `amount` to `to`.
pub fn encode(to: &[u8; 20], amount: u128) -> [u8; 68] {
    let mut out = [0u8; 68];
    out[..4].copy_from_slice(&TRANSFER);
    out[16..36].copy_from_slice(to);
    out[52..68].copy_from_slice(&amount.to_be_bytes());
    out
}

/// What a transaction pays, if it is a NOX payment: a transfer call, worth
/// no ether, sent to `token`, the NOX contract on its chain (`None` when the
/// chain has none, so nothing there is a NOX payment).
pub fn payment(
    to: &[u8; 20],
    value: &[u8; 32],
    data: &[u8],
    token: Option<[u8; 20]>,
) -> Option<([u8; 20], u128)> {
    if token != Some(*to) || value.iter().any(|b| *b != 0) {
        return None;
    }
    transfer(data)
}
