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

//! A descriptor's PEM armour and its two encrypted layers.

use std::format;
use std::string::String;
use std::vec::Vec;

use aes::Aes256;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ctr::cipher::{KeyIvInit, StreamCipher};
use sha3::digest::{ExtendableOutput, Update, XofReader};
use sha3::{Digest, Sha3_256, Shake256};

pub fn pem(kind: &str, data: &[u8]) -> String {
    let b = STANDARD.encode(data);
    let lines: Vec<&str> =
        b.as_bytes().chunks(64).map(|c| core::str::from_utf8(c).unwrap()).collect();
    format!("-----BEGIN {kind}-----\n{}\n-----END {kind}-----\n", lines.join("\n"))
}

pub fn layer(
    plain: &str,
    secret: &[u8],
    subcred: &[u8; 32],
    revision: u64,
    salt: [u8; 16],
    constant: &[u8],
) -> Vec<u8> {
    let mut data = plain.as_bytes().to_vec();
    data.resize(data.len().div_ceil(10_000) * 10_000, 0);
    let mut kdf = Shake256::default();
    for part in [secret, subcred, &revision.to_be_bytes(), &salt, constant] {
        kdf.update(part);
    }
    let mut keys = [0u8; 80];
    kdf.finalize_xof().read(&mut keys);
    let mut cipher = ctr::Ctr128BE::<Aes256>::new(keys[..32].into(), keys[32..48].into());
    cipher.apply_keystream(&mut data);
    let mut mac = Sha3_256::new();
    Digest::update(&mut mac, 32u64.to_be_bytes());
    Digest::update(&mut mac, &keys[48..]);
    Digest::update(&mut mac, 16u64.to_be_bytes());
    Digest::update(&mut mac, salt);
    Digest::update(&mut mac, &data);
    let mut out = salt.to_vec();
    out.extend_from_slice(&data);
    out.extend_from_slice(&mac.finalize());
    out
}
