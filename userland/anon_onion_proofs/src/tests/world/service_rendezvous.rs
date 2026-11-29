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

//! How the simulated service answers an introduction with RENDEZVOUS1.

use std::vec::Vec;

use sha3::digest::{ExtendableOutput, Update, XofReader};
use sha3::Shake256;
use x25519_dalek::{PublicKey, StaticSecret};

use super::{mac, t, Request, Service, PROTOID};

impl Service {
    /// RENDEZVOUS1's handshake for `request` through intro point `i`, with
    /// the service's ephemeral `y`, and the 128 hop key bytes. `tamper`
    /// spoils the MAC.
    pub fn rendezvous(
        &self,
        i: usize,
        request: &Request,
        y: &StaticSecret,
        tamper: bool,
    ) -> ([u8; 64], [u8; 128]) {
        let keys = &self.intro[i];
        let auth = keys.auth.verifying_key().to_bytes();
        let big_y = PublicKey::from(y).to_bytes();
        let x = PublicKey::from(request.client);
        let xy = y.diffie_hellman(&x).to_bytes();
        let xb = keys.enc.diffie_hellman(&x).to_bytes();
        let mut secret = Vec::new();
        for part in [&xy[..], &xb, &auth, &keys.enc_public, &request.client, &big_y, PROTOID] {
            secret.extend_from_slice(part);
        }
        let seed = mac(&secret, &[&t(":hs_key_extract")]);
        let verify = mac(&secret, &[&t(":hs_verify")]);
        let mut auth_mac = mac(
            &[&verify[..], &auth, &keys.enc_public, &big_y, &request.client, PROTOID, b"Server"]
                .concat(),
            &[&t(":hs_mac")],
        );
        if tamper {
            auth_mac[0] ^= 1;
        }
        let mut kdf = Shake256::default();
        kdf.update(&seed);
        kdf.update(&t(":hs_key_expand"));
        let mut hop = [0u8; 128];
        kdf.finalize_xof().read(&mut hop);
        let mut handshake = [0u8; 64];
        handshake[..32].copy_from_slice(&big_y);
        handshake[32..].copy_from_slice(&auth_mac);
        (handshake, hop)
    }
}
