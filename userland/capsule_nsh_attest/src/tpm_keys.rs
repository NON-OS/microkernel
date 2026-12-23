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

//! The TPM keys of the enrolment request (docs/nsh/nsh-v1-ek.md), in the
//! forms `nsh-enrol credential` takes: `ek.public`, the TPM2B_PUBLIC of the
//! endorsement key, P-256 first and RSA 2048 when the TPM has no P-256 EK;
//! `ek.cert`, its certificate as the manufacturer wrote it into the TPM,
//! when it holds one; and `ak.public`, the TPM2B_PUBLIC of the attestation
//! key that quotes `enrol.doc`. Every value is public: the registrar checks
//! the EK chain and makes a credential that only this TPM can recover.

use crate::store;
use nonos_libc::enroll::{
    ak_public, ek_certificate, ek_public, split_public, CERT_MAX, EK_ECC_P256, EK_RSA2048,
    NAME_LEN, PUBLIC_MAX,
};

pub const EK_PUBLIC_PATH: &[u8] = b"/nonos/nsh/ek.public";
pub const EK_CERT_PATH: &[u8] = b"/nonos/nsh/ek.cert";
pub const AK_PUBLIC_PATH: &[u8] = b"/nonos/nsh/ak.public";

/// The TPM2B_PUBLIC in a public answer of `n` bytes, or None.
fn area(buf: &[u8], n: i64) -> Option<&[u8]> {
    let answer = buf.get(..usize::try_from(n).ok().filter(|n| *n > 0)?)?;
    split_public(answer).map(|(_, area)| area)
}

/// The first EK the TPM gives, with its kind.
fn ek(buf: &mut [u8; PUBLIC_MAX]) -> Option<(u64, usize)> {
    [EK_ECC_P256, EK_RSA2048].into_iter().find_map(|kind| {
        let n = ek_public(kind, buf);
        let len = area(&buf[..], n)?.len();
        Some((kind, len))
    })
}

/// Writes the three files; false when the TPM gives no EK or no AK, or a
/// file is not written. A TPM with no EK certificate writes none, and the
/// operator brings the one its manufacturer publishes.
/// The kind of the EK this TPM holds, ECC before RSA, as `write` takes it.
pub fn ek_kind() -> Option<u64> {
    ek(&mut [0u8; PUBLIC_MAX]).map(|(kind, _)| kind)
}

pub fn write() -> bool {
    let mut ek_buf = [0u8; PUBLIC_MAX];
    let Some((kind, len)) = ek(&mut ek_buf) else { return false };
    let Some(ek_area) = ek_buf.get(NAME_LEN..NAME_LEN + len) else { return false };
    let mut ak_buf = [0u8; PUBLIC_MAX];
    let n = ak_public(&mut ak_buf);
    let Some(ak_area) = area(&ak_buf, n) else { return false };
    let mut cert = [0u8; CERT_MAX];
    let n = ek_certificate(kind, &mut cert);
    let cert = usize::try_from(n).ok().filter(|n| *n > 0).and_then(|n| cert.get(..n));
    let cert_ok = cert.is_none_or(|c| store::put(EK_CERT_PATH, c));
    cert_ok && store::put(EK_PUBLIC_PATH, ek_area) && store::put(AK_PUBLIC_PATH, ak_area)
}
