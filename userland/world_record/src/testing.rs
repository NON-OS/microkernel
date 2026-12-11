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

//! For tests (feature `testing`): a publisher with throwaway keys from a
//! seed, which makes and signs records. Nothing here is a real key.

use alloc::string::String;
use alloc::vec::Vec;

use crate::encode::{attach, message, unsigned};
use crate::listing_id::listing_id;
use crate::record::{Body, Publisher, Record};

pub struct Signer {
    ed: nonos_ed25519::KeyPair,
    ml: nonos_mldsa65::SecretKey,
    pub publisher: Publisher,
}

fn fill(mut n: u8) -> impl FnMut(&mut [u8]) -> bool {
    move |o| {
        o.iter_mut().for_each(|b| {
            n = n.wrapping_mul(37).wrapping_add(11);
            *b = n
        });
        true
    }
}

impl Signer {
    pub fn new(seed: u8) -> Signer {
        let (ml_pub, ml) = nonos_mldsa65::keypair(&mut fill(seed)).expect("a key from the seed");
        let ed = nonos_ed25519::KeyPair::from_seed([seed; 32]);
        Signer { publisher: Publisher { ed25519: ed.public, mldsa65: ml_pub }, ed, ml }
    }

    /// `body` as the record of this publisher, signed.
    pub fn sign(&self, seq: u64, expiry_ms: u64, body: Body) -> Vec<u8> {
        let r = Record { publisher: self.publisher.clone(), seq, expiry_ms, body };
        let part = unsigned(&r);
        let msg = message(&part);
        let ed = nonos_ed25519::sign(&self.ed, &msg).to_bytes();
        let ml = nonos_mldsa65::sign(&self.ml, &msg, &mut fill(3)).expect("signed");
        attach(part, &ed, &ml)
    }

    pub fn listing(&self, app_id: &str, seq: u64, expiry_ms: u64) -> Vec<u8> {
        let id = listing_id(&self.publisher.ed25519, app_id);
        let body = Body::Listing {
            machine_id: [7; 32],
            app_id: String::from(app_id),
            listing_id: id,
            release: Vec::from(&b"release"[..]),
            receipt: Vec::from(&b"receipt"[..]),
            shape: Vec::from(&b"shape"[..]),
        };
        self.sign(seq, expiry_ms, body)
    }

    pub fn tombstone(&self, app_id: &str, seq: u64, expiry_ms: u64) -> Vec<u8> {
        let id = listing_id(&self.publisher.ed25519, app_id);
        self.sign(seq, expiry_ms, Body::Tombstone { app_id: String::from(app_id), listing_id: id })
    }

    pub fn hello(&self, seq: u64, expiry_ms: u64) -> Vec<u8> {
        self.sign(seq, expiry_ms, Body::Hello { machine_id: [7; 32], nym: [9; 96] })
    }
}
