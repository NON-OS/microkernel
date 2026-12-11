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

//! The keys of a pair. Both machines hold the X-Wing secret and the two
//! messages that made it; the keys are HKDF-SHA-512 of the secret, salted
//! with the SHA-512 of those messages, one per purpose: a sealing key for
//! each direction, the key the code is proved under, and the name of the
//! pair. A machine in the middle holds a different secret with each side,
//! so nothing made under these keys on one side holds on the other.

use nonos_hash::{hkdf512_expand, hkdf512_extract, wipe, Sha512};
use nsh_crypto::Secret;

use crate::MeshError;

pub struct Keys {
    /// Seals what the machine that shows the code sends.
    pub shows: Secret<32>,
    /// Seals what the machine the code is typed on sends.
    pub types: Secret<32>,
    /// The key every commitment to a digit is made under.
    pub commit: Secret<32>,
    /// The name of the pair, the same on both machines.
    pub id: [u8; 32],
}

pub fn keys(secret: &Secret<32>, ek: &[u8], ct: &[u8]) -> Result<Keys, MeshError> {
    let mut said = Sha512::new();
    said.update(b"tide.mesh.pair.v1");
    said.update(ek);
    said.update(ct);
    let mut prk = hkdf512_extract(&said.finalize(), secret.expose());
    let made = (|| {
        Some(Keys {
            shows: Secret::take(&mut part(&prk, b"shows")?),
            types: Secret::take(&mut part(&prk, b"types")?),
            commit: Secret::take(&mut part(&prk, b"commit")?),
            id: part(&prk, b"id")?,
        })
    })();
    wipe(&mut prk);
    made.ok_or(MeshError::Key)
}

fn part(prk: &[u8; 64], info: &[u8]) -> Option<[u8; 32]> {
    let mut out = [0u8; 32];
    hkdf512_expand(prk, info, &mut out).ok()?;
    Some(out)
}
