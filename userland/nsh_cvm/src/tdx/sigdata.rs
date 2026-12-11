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

//! The signature data of a quote (Intel, "TDX DCAP Quoting Library API",
//! A.4.1): the quote signature and the attestation key, then certification
//! data of type 6, which holds the quoting enclave report, its signature
//! by the PCK, the QE authentication data, and certification data of type
//! 5, the PCK chain in PEM.

use super::quote::{u16_at, u32_at};

/// QE report certification data, and the PCK chain in PEM within it.
pub const CERT_QE_REPORT: u16 = 6;
pub const CERT_PCK_CHAIN: u16 = 5;
/// An SGX REPORT body.
pub const QE_REPORT_LEN: usize = 384;

pub struct SigData<'a> {
    /// r then s, big-endian, 32 bytes each.
    pub quote_sig: &'a [u8; 64],
    /// x then y of the P-256 attestation key.
    pub attest_key: &'a [u8; 64],
    pub qe_report: &'a [u8; QE_REPORT_LEN],
    pub qe_sig: &'a [u8; 64],
    pub qe_auth: &'a [u8],
    /// The PEM chain, the leaf first, with no trailing zero bytes.
    pub pem: &'a [u8],
}

fn arr<const N: usize>(b: &[u8], at: usize) -> Option<&[u8; N]> {
    b.get(at..at + N)?.try_into().ok()
}

/// The signature data in `d`, which must be exactly that.
pub fn parse(d: &[u8]) -> Option<SigData<'_>> {
    let quote_sig = arr::<64>(d, 0)?;
    let attest_key = arr::<64>(d, 64)?;
    if u16_at(d, 128)? != CERT_QE_REPORT || u32_at(d, 130)? as usize != d.len().checked_sub(134)? {
        return None;
    }
    let c = &d[134..];
    let qe_report = arr::<QE_REPORT_LEN>(c, 0)?;
    let qe_sig = arr::<64>(c, QE_REPORT_LEN)?;
    let auth_len = u16_at(c, 448)? as usize;
    let qe_auth = c.get(450..450 + auth_len)?;
    let at = 450 + auth_len;
    if u16_at(c, at)? != CERT_PCK_CHAIN
        || u32_at(c, at + 2)? as usize != c.len().checked_sub(at + 6)?
    {
        return None;
    }
    let mut pem = &c[at + 6..];
    while let [rest @ .., 0] = pem {
        pem = rest;
    }
    Some(SigData { quote_sig, attest_key, qe_report, qe_sig, qe_auth, pem })
}
