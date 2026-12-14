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

//! A publish document as the kernel of ADR 0003 would write it, made with
//! keys the proofs hold: a quote over PCR 8 and 9 whose extraData is the
//! qualifying data of the head and the developer key and whose signer is
//! the qualified name of the publish key, signed by that key. Each field
//! can be set apart, so a test changes one thing.

use nonos_hash::sha256;
use nsh_attest::publish::{qualified_name, qualifying, PUB_MAGIC, PUB_PCRS, PUB_VERSION};

use super::ak::Key;
use super::attest::Quote;
use super::sig::tpmt;

pub struct Pub {
    pub magic: [u8; 8],
    pub version: u32,
    pub head: [u8; 32],
    pub app_key: [u8; 32],
    pub pcr8: [u8; 32],
    pub pcr9: [u8; 32],
    pub quote: Quote,
    /// The key whose point the document carries.
    pub carried: u8,
    /// The key that signs the quote.
    pub signs: u8,
    pub trailing: Vec<u8>,
}

impl Pub {
    /// A document every check passes, for this head and developer key.
    pub fn honest(head: [u8; 32], app_key: [u8; 32]) -> Pub {
        let (pcr8, pcr9) = ([8; 32], [9; 32]);
        let mut quote = Quote::honest(&qualifying(&head, &app_key), &PUB_PCRS, &[pcr8, pcr9]);
        quote.signer = qualified_name(&Key::new(PUB_KEY).public()).to_vec();
        let (magic, version) = (*PUB_MAGIC, PUB_VERSION);
        let trailing = Vec::new();
        let (carried, signs) = (PUB_KEY, PUB_KEY);
        Pub { magic, version, head, app_key, pcr8, pcr9, quote, carried, signs, trailing }
    }

    pub fn bytes(&self) -> Vec<u8> {
        let attest = self.quote.bytes();
        let (r, s) = Key::new(self.signs).sign(&sha256(&attest), 0);
        let signature = tpmt(0x0018, 0x000B, &r, &s);
        let mut out = self.magic.to_vec();
        out.extend(self.version.to_be_bytes());
        for field in [&self.head, &self.app_key, &self.pcr8, &self.pcr9] {
            out.extend(field);
        }
        for sized in [&attest[..], &signature[..], &Key::new(self.carried).public()[..]] {
            out.extend((sized.len() as u32).to_be_bytes());
            out.extend(sized);
        }
        out.extend(&self.trailing);
        out
    }
}

/// The tag of the publish key the proofs hold, apart from the machine key.
pub const PUB_KEY: u8 = 0x50;
