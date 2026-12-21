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

//! The chain through the kernel: the trust anchor policy decoded as the
//! kernel bakes it, the certificate as `preflight` checks it, and the
//! manifest as the spawn gate checks it up to its payload step. The ELF is
//! not committed, so an image of no bytes stops the check there, after the
//! binding, the namespace, the ceiling and every signature; the triple, the
//! endpoints and the grant after it are not checked here.

use crate::security::capsule_attest::MeasuredImage;
use crate::security::capsule_manifest::{
    decode, verify_with_publisher_measured, DeclaredEndpoint, ManifestVerifyError,
};
use crate::security::nonos_id_cert::{decode as decode_cert, verify, NONOS_PRODUCTION_POLICY};
use crate::security::nonos_trust_anchor::decode as decode_policy;

use super::chain::Chain;
use super::rule::{of_kernel_cert, of_kernel_manifest, Rule};

pub fn run(chain: &Chain, now_ms: Option<u64>) -> Result<(), Rule> {
    let policy = decode_policy(&chain.policy).map_err(|_| Rule::Decode)?;
    let sig_policy = &NONOS_PRODUCTION_POLICY;
    let id = verify(&chain.cert, &policy, sig_policy, now_ms).map_err(of_kernel_cert)?;
    let Some(bytes) = chain.manifest.as_deref() else { return Ok(()) };
    let cert = decode_cert(&chain.cert).map_err(|_| Rule::Decode)?;
    // The verify below decodes the same bytes first and refuses as Decode.
    let declared = decode(bytes).map_err(|_| Rule::Decode)?;
    let endpoints: Vec<DeclaredEndpoint<'_>> = declared
        .endpoints
        .iter()
        .map(|e| DeclaredEndpoint { kind: e.kind, port: e.port, name: e.name_str() })
        .collect();
    verify_with_publisher_measured(
        bytes,
        &chain.cert,
        &cert,
        &id,
        &policy,
        sig_policy,
        &MeasuredImage::of(&[]),
        declared.target_triple_str(),
        declared.required_caps,
        &endpoints,
    )
    .map_or_else(
        |e| match e {
            ManifestVerifyError::PayloadHashMismatch => Ok(()),
            refused => Err(of_kernel_manifest(refused)),
        },
        |_| Ok(()),
    )
}
