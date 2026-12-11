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

//! A record laid out by hand and signed under the domain with no field
//! checked, as a writer that skips the checks would send it: the reader must
//! refuse it by its own checks, not trust that the writer made them.

use nonos_ed25519::KeyPair;
use nonos_review::{Review, SIGN_DOMAIN};

pub fn forged(r: &Review, kp: &KeyPair) -> Vec<u8> {
    let mut b = b"NRV1".to_vec();
    b.extend_from_slice(&[1, r.stars, 0, 0]);
    b.extend_from_slice(&r.release);
    b.extend_from_slice(&r.receipt);
    b.extend_from_slice(&r.written_at.to_le_bytes());
    b.extend_from_slice(&r.key);
    b.extend_from_slice(&(r.listing.len() as u16).to_le_bytes());
    b.extend_from_slice(&(r.text.len() as u16).to_le_bytes());
    b.extend_from_slice(&r.listing);
    b.extend_from_slice(r.text.as_bytes());
    let sig = nonos_ed25519::sign(kp, &[&SIGN_DOMAIN[..], &b].concat());
    b.extend_from_slice(&sig.to_bytes());
    b
}
