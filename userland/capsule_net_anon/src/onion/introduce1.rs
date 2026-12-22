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

//! INTRODUCE1, the one cell a client encrypts and MACs to the service
//! (Tor hs_cell.c, src/trunnel/hs/cell_introduce1.trunnel).

extern crate alloc;

use alloc::vec::Vec;

use nonos_aes::Ctr256Be;

use crate::crypto::keccak::mac_sha3_256;

use super::cells::COOKIE_BYTES;
use super::hs_ntor::IntroKeys;
use super::pow::EXTENSION_BYTES;

/// HS_CELL_INTRODUCE1_MIN_SIZE: the cleartext and the plaintext of the
/// encrypted part are padded to at least this, so INTRODUCE1 cells do not
/// differ in length by what they carry.
const INTRODUCE1_MIN: usize = 246;
const AUTH_KEY_ED25519: u8 = 2;
const ONION_KEY_NTOR: u8 = 1;

/// INTRODUCE1 to the introduction point whose service auth key is `auth`,
/// asking the service to meet us at the rendezvous point with `cookie`,
/// whose ntor key is `rp_onion_key` and whose link specifiers (count
/// first) are `rp_specs`. `client` is the X of the client; `keys` from `intro_keys`.
/// `pow` is the extension field of a solved puzzle, carried in the encrypted
/// part where only the service reads it. `None` when the cell would not
/// fit in one relay message.
pub fn introduce1(
    auth: &[u8; 32],
    client: &[u8; 32],
    keys: &IntroKeys,
    cookie: &[u8; COOKIE_BYTES],
    rp: (&[u8; 32], &[u8]),
    pow: Option<&[u8; EXTENSION_BYTES]>,
) -> Option<Vec<u8>> {
    let (rp_onion_key, rp_specs) = rp;
    let mut cell = Vec::with_capacity(crate::cell::RELAY_BODY_BYTES);
    cell.extend_from_slice(&[0u8; 20]);
    cell.push(AUTH_KEY_ED25519);
    cell.extend_from_slice(&32u16.to_be_bytes());
    cell.extend_from_slice(auth);
    cell.push(0);

    let mut plain = Vec::with_capacity(INTRODUCE1_MIN);
    plain.extend_from_slice(cookie);
    match pow {
        Some(field) => {
            plain.push(1);
            plain.extend_from_slice(field);
        }
        None => plain.push(0),
    }
    plain.push(ONION_KEY_NTOR);
    plain.extend_from_slice(&32u16.to_be_bytes());
    plain.extend_from_slice(rp_onion_key);
    plain.extend_from_slice(rp_specs);
    if cell.len() + plain.len() < INTRODUCE1_MIN {
        plain.resize(INTRODUCE1_MIN - cell.len(), 0);
    }
    Ctr256Be::new(&keys.enc).apply(&mut plain);

    cell.extend_from_slice(client);
    cell.extend_from_slice(&plain);
    let mac = mac_sha3_256(&keys.mac, &cell);
    cell.extend_from_slice(&mac);
    (cell.len() <= crate::cell::RELAY_BODY_BYTES).then_some(cell)
}
