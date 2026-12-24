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

//! The handshake transcript, kept as a running hash.

use sha2::{Digest as _, Sha256, Sha384};

use super::digest::{Digest, Hash};

/*
 * RFC 8446 section 4.4.1 only ever asks for the hash of the transcript up to
 * some message. The bytes themselves were kept and re-hashed whole for the
 * handshake keys, for CertificateVerify (after cloning them), for Finished and
 * for the application keys. A running state answers each of those by copying
 * a hundred bytes of hash state, however long the certificate chain was.
 */
/*
 * The hash is the one the suite names, so the transcript is begun once the
 * ServerHello has named it; a HelloRetryRequest, which would have the
 * client hash its first ClientHello before knowing, is refused.
 */
#[derive(Clone)]
pub enum Transcript {
    Sha256(Sha256),
    Sha384(Sha384),
}

impl Transcript {
    pub fn new(hash: Hash) -> Self {
        match hash {
            Hash::Sha256 => Transcript::Sha256(Sha256::new()),
            Hash::Sha384 => Transcript::Sha384(Sha384::new()),
        }
    }

    /// The hash it runs.
    pub fn hash(&self) -> Hash {
        match self {
            Transcript::Sha256(_) => Hash::Sha256,
            Transcript::Sha384(_) => Hash::Sha384,
        }
    }

    /// Append one whole handshake message.
    pub fn push(&mut self, message: &[u8]) {
        match self {
            Transcript::Sha256(h) => h.update(message),
            Transcript::Sha384(h) => h.update(message),
        }
    }

    /// The hash of everything pushed so far; the running state is kept.
    pub fn digest(&self) -> Digest {
        let mut out = Digest::zero(self.hash());
        match self {
            Transcript::Sha256(h) => out.bytes_mut().copy_from_slice(&h.clone().finalize()),
            Transcript::Sha384(h) => out.bytes_mut().copy_from_slice(&h.clone().finalize()),
        }
        out
    }
}
