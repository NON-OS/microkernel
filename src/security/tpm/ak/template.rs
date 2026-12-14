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

use alloc::vec::Vec;

use super::attributes::OBJECT_ATTRIBUTES;

const TPM_ALG_ECC: u16 = 0x0023;
const TPM_ALG_SHA256: u16 = 0x000B;
const TPM_ALG_NULL: u16 = 0x0010;
const TPM_ALG_ECDSA: u16 = 0x0018;
const TPM_ECC_NIST_P256: u16 = 0x0003;

/// The template whose derivation gives this machine its identity.
///
/// A primary key is derived from the hierarchy's seed and this template, so
/// the same TPM produces the same key every boot without anything being
/// stored. That is what lets an amnesic system still have an identity a
/// counterparty can pin across reboots: change one byte here and the machine
/// becomes a different one to every verifier.
pub(in crate::security::tpm) fn ak_template() -> Vec<u8> {
    with_unique(&[])
}

/// The same template with `unique_x` as the x coordinate of the unique
/// field and an empty y: the machine key passes nothing, a publish key the
/// value derived from its developer key (publish_template.rs). The TPM
/// derives a primary from the seed and the whole template, so another
/// unique field gives another key under the same seed.
pub(in crate::security::tpm) fn with_unique(unique_x: &[u8]) -> Vec<u8> {
    let mut pubarea = Vec::with_capacity(64 + unique_x.len());
    pubarea.extend_from_slice(&TPM_ALG_ECC.to_be_bytes());
    pubarea.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    pubarea.extend_from_slice(&OBJECT_ATTRIBUTES.to_be_bytes());
    // authPolicy: empty, so authorization is the empty password rather than a
    // policy session.
    pubarea.extend_from_slice(&0u16.to_be_bytes());

    // TPMS_ECC_PARMS: no symmetric algorithm on a signing key, ECDSA over
    // SHA-256, P-256, and no key derivation function.
    pubarea.extend_from_slice(&TPM_ALG_NULL.to_be_bytes());
    pubarea.extend_from_slice(&TPM_ALG_ECDSA.to_be_bytes());
    pubarea.extend_from_slice(&TPM_ALG_SHA256.to_be_bytes());
    pubarea.extend_from_slice(&TPM_ECC_NIST_P256.to_be_bytes());
    pubarea.extend_from_slice(&TPM_ALG_NULL.to_be_bytes());

    // unique: x as given, y empty. For the machine key both are empty, so
    // the TPM fills them from the derivation alone.
    pubarea.extend_from_slice(&(unique_x.len() as u16).to_be_bytes());
    pubarea.extend_from_slice(unique_x);
    pubarea.extend_from_slice(&0u16.to_be_bytes());

    let mut out = Vec::with_capacity(2 + pubarea.len());
    out.extend_from_slice(&(pubarea.len() as u16).to_be_bytes());
    out.extend_from_slice(&pubarea);
    out
}
