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

//! The part of X.509 (RFC 5280, 4.1) the vendor chains use: one signature
//! algorithm, RSA and P-384 subject keys, and the vendor extensions. A
//! certificate in any other shape is refused, never read around.

mod crl;
mod ext;
mod key;
mod parse;
mod revocation;
mod sig;
pub mod time;

pub use crl::{parse_crl, Crl, MAX_CRL};
pub use ext::Extensions;
pub use key::Key;
pub use parse::parse;
pub use revocation::revoked_under;
pub use sig::{verify_p256, verify_p384, verify_pkcs1_sha256, verify_pss_sha384};

/// RSASSA-PSS with SHA-384, MGF1 with SHA-384, a 48-byte salt and trailer
/// field 1 (RFC 4055, 3.1), as the vendor encodes the AlgorithmIdentifier:
/// with the trailer field written out (older certificates) or left out as
/// its default (newer ones). Compared whole: no other encoding is read.
pub const PSS_SHA384: [u8; 72] = [
    0x30, 0x46, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0a, 0x30, 0x39, 0xa0,
    0x0f, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x02, 0x05, 0x00,
    0xa1, 0x1c, 0x30, 0x1a, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x08, 0x30,
    0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x02, 0x05, 0x00, 0xa2, 0x03,
    0x02, 0x01, 0x30, 0xa3, 0x03, 0x02, 0x01, 0x01,
];

/// Whether `alg` is RSASSA-PSS with SHA-384 in either of its encodings.
pub fn is_pss_sha384(alg: &[u8]) -> bool {
    let short = [&[0x30, 0x41][..], &PSS_SHA384[2..13], &[0x30, 0x34], &PSS_SHA384[15..67]];
    alg == PSS_SHA384 || alg.iter().eq(short.iter().flat_map(|s| s.iter()))
}

/// sha256WithRSAEncryption (RFC 4055, 5), as the TPM vendor chains sign.
pub const RSA_SHA256: [u8; 15] =
    [0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0b, 0x05, 0x00];

/// ECDSA with SHA-384 (RFC 5758, 3.2), as an Intel PCK chain signs.
pub const ECDSA_SHA384: [u8; 12] =
    [0x30, 0x0a, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x03];

/// ECDSA with SHA-256 (RFC 5758, 3.2), as an Intel PCK chain signs.
pub const ECDSA_SHA256: [u8; 12] =
    [0x30, 0x0a, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02];

/// One certificate, every field a slice of the bytes it was read from.
pub struct Cert<'a> {
    /// The TBSCertificate whole: what the issuer signed.
    pub tbs: &'a [u8],
    /// The serialNumber INTEGER content, as a revocation list names it.
    pub serial: &'a [u8],
    /// The AlgorithmIdentifier whole, the same inside and outside the TBS.
    pub alg: &'a [u8],
    /// The signature bits.
    pub sig: &'a [u8],
    /// The issuer and subject Names whole, compared byte for byte.
    pub issuer: &'a [u8],
    pub subject: &'a [u8],
    /// The validity period, seconds since the epoch, both ends included.
    pub not_before: u64,
    pub not_after: u64,
    pub key: Key<'a>,
    pub ext: Extensions<'a>,
}

impl Cert<'_> {
    /// Whether `issuer` signed this certificate: its subject is the issuer of this
    /// one and its key verifies the signature of this one.
    pub fn signed_by(&self, issuer: &Cert<'_>) -> bool {
        self.issuer == issuer.subject && issuer.key.verifies(self.alg, self.tbs, self.sig)
    }

    /// Whether `now`, seconds since the epoch, falls in the validity period.
    pub fn valid_at(&self, now: u64) -> bool {
        self.not_before <= now && now <= self.not_after
    }
}
