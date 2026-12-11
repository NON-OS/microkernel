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

//! The key agreement (RFC 8422 5.10): the ECDHE share this client sends and
//! the premaster secret it agrees with the server. The secrets derived from
//! it are in `schedule`.

mod schedule;

pub use schedule::{directions, master_secret, verify_data};

use nonos_libc::random_fill;
use p256::elliptic_curve::sec1::ToSec1Point;
use p256::{FieldBytes, PublicKey, SecretKey};

use super::error::Tls12Error;

/// A secret that is wiped when it goes out of scope, on every path.
pub struct Secret<const N: usize>(pub [u8; N]);

impl<const N: usize> Drop for Secret<N> {
    fn drop(&mut self) {
        crate::crypto::wipe::wipe(&mut self.0);
    }
}

/// The ECDHE share of this client: the scalar, wiped when dropped, and the point
/// the client sends.
pub struct Share {
    scalar: [u8; 32],
    pub public: [u8; 65],
}

impl Drop for Share {
    fn drop(&mut self) {
        crate::crypto::wipe::wipe(&mut self.scalar);
    }
}

impl Share {
    /// A fresh scalar. One that is zero or not below the group order is
    /// drawn again; eight refusals in a row mean the source is broken.
    pub fn generate() -> Result<Self, Tls12Error> {
        for _ in 0..8 {
            let mut scalar = [0u8; 32];
            if random_fill(&mut scalar[..]) != scalar.len() as i64 {
                return Err(Tls12Error::Crypto);
            }
            if let Ok(secret) = SecretKey::from_bytes(&FieldBytes::from(scalar)) {
                let point = secret.public_key().to_sec1_point(false);
                let mut public = [0u8; 65];
                public.copy_from_slice(point.as_bytes());
                return Ok(Self { scalar, public });
            }
            crate::crypto::wipe::wipe(&mut scalar);
        }
        Err(Tls12Error::Crypto)
    }

    /// The premaster secret: the x coordinate of this share scalar times the
    /// server point. A point off the curve, or the identity, is refused.
    pub fn agree(&self, peer: &[u8; 65]) -> Result<Secret<32>, Tls12Error> {
        let secret = SecretKey::from_bytes(&FieldBytes::from(self.scalar))
            .map_err(|_| Tls12Error::Crypto)?;
        let public = PublicKey::from_sec1_bytes(peer).map_err(|_| Tls12Error::Crypto)?;
        let product = p256::ecdh::diffie_hellman(secret.to_nonzero_scalar(), public.as_affine());
        let mut out = Secret([0u8; 32]);
        out.0.copy_from_slice(product.raw_secret_bytes());
        Ok(out)
    }
}
