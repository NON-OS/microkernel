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

//! The Intel TDX quote, versions 4 and 5 (Intel, "TDX DCAP Quoting Library
//! API", appendix A.3 and A.4): a 48-byte header, the TD report, and the
//! signature data. All integers are little-endian. Nothing may trail.

/// The TEE type of a TD, and the attestation key type ECDSA P-256.
pub const TEE_TDX: u32 = 0x81;
pub const ECDSA_P256: u16 = 2;
/// The Intel quoting enclave vendor id.
pub const INTEL_QE_VENDOR: [u8; 16] = [
    0x93, 0x9a, 0x72, 0x33, 0xf7, 0x9c, 0x4c, 0xa9, 0x94, 0x0a, 0x0d, 0xb3, 0x95, 0x7f, 0x06, 0x07,
];
/// A TDX 1.0 TD report body, and a TDX 1.5 one (version 5, body type 3).
pub const TD10_LEN: usize = 584;
pub const TD15_LEN: usize = 648;
/// The largest quote read: the PCK chain makes most of it.
pub const MAX_QUOTE: usize = 16384;

/// Why a quote does not parse. Each is its own refusal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuoteFault {
    Format,
    Version,
    KeyType,
    Tee,
    QeVendor,
    Body,
}

/// A quote, every field a slice of the bytes it was read from.
pub struct Quote<'a> {
    pub version: u16,
    /// What the attestation key signed: the header and the body, with the
    /// body type and size between them on version 5.
    pub signed: &'a [u8],
    pub body: &'a [u8],
    pub sig_data: &'a [u8],
}

pub(crate) fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

pub(crate) fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// The quote in `q`, which must be exactly one quote.
pub fn parse(q: &[u8]) -> Result<Quote<'_>, QuoteFault> {
    use QuoteFault as F;
    if q.len() > MAX_QUOTE || q.len() < 48 {
        return Err(F::Format);
    }
    let version = u16_at(q, 0).ok_or(F::Format)?;
    if version != 4 && version != 5 {
        return Err(F::Version);
    }
    if u16_at(q, 2) != Some(ECDSA_P256) {
        return Err(F::KeyType);
    }
    if u32_at(q, 4) != Some(TEE_TDX) {
        return Err(F::Tee);
    }
    if q[12..28] != INTEL_QE_VENDOR {
        return Err(F::QeVendor);
    }
    let (body_at, body_len) = match version {
        4 => (48, TD10_LEN),
        _ => {
            let size = u32_at(q, 50).ok_or(F::Format)? as usize;
            match (u16_at(q, 48).ok_or(F::Format)?, size) {
                (2, TD10_LEN) | (3, TD15_LEN) => (54, size),
                _ => return Err(F::Body),
            }
        }
    };
    let end = body_at + body_len;
    let body = q.get(body_at..end).ok_or(F::Format)?;
    let sig_len = u32_at(q, end).ok_or(F::Format)? as usize;
    let sig_data = q.get(end + 4..).ok_or(F::Format)?;
    if sig_data.len() != sig_len {
        return Err(F::Format);
    }
    Ok(Quote { version, signed: &q[..end], body, sig_data })
}
