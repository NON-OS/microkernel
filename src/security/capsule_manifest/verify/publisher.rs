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

//! Verify the publisher signature and the manifest admission rules.

use crate::security::nonos_id_cert::{NonosIdCertificate, SignaturePolicy, VerifiedNonosId};
use crate::security::nonos_trust_anchor::NonosTrustAnchorPolicy;

use super::super::decode::parse::decode_with_signed_region;
use super::super::error::ManifestVerifyError;
use super::super::schema::VerifiedManifest;

use super::endpoint_drift::DeclaredEndpoint;
use super::{
    caps, capsule_id, cert_binding, dispatch, endpoint_drift, namespace, payload, target_triple,
};

/// Measure the payload and check every admission rule before returning grants.
pub fn verify_with_publisher(
    manifest_bytes: &[u8],
    nonos_id_cert_bytes: &[u8],
    cert: &NonosIdCertificate,
    verified_id: &VerifiedNonosId,
    policy: &NonosTrustAnchorPolicy,
    sig_policy: &SignaturePolicy<'_>,
    payload: &[u8],
    target_triple: &str,
    granted_caps: u64,
    declared_endpoints: &[DeclaredEndpoint<'_>],
) -> Result<(VerifiedManifest, u64), ManifestVerifyError> {
    verify_with_publisher_measured(
        manifest_bytes,
        nonos_id_cert_bytes,
        cert,
        verified_id,
        policy,
        sig_policy,
        &crate::security::capsule_attest::measure::measure(payload),
        target_triple,
        granted_caps,
        declared_endpoints,
    )
}

/// As `verify_with_publisher`, for a caller that has measured the payload
/// itself: `payload_digest` is the BLAKE3 of the image about to run.
pub fn verify_with_publisher_measured(
    manifest_bytes: &[u8],
    nonos_id_cert_bytes: &[u8],
    cert: &NonosIdCertificate,
    verified_id: &VerifiedNonosId,
    policy: &NonosTrustAnchorPolicy,
    sig_policy: &SignaturePolicy<'_>,
    payload_digest: &[u8; 32],
    target_triple: &str,
    granted_caps: u64,
    declared_endpoints: &[DeclaredEndpoint<'_>],
) -> Result<(VerifiedManifest, u64), ManifestVerifyError> {
    let (manifest, signed) = decode_with_signed_region(manifest_bytes)?;
    cert_binding::check(&manifest, nonos_id_cert_bytes)?;
    namespace::check(&manifest, cert)?;
    caps::check_ceiling(&manifest, verified_id.allowed_caps_ceiling)?;
    for alg in sig_policy.required.iter().copied() {
        dispatch::run(alg, &manifest, cert, policy, signed)?;
    }
    payload::check(&manifest, payload_digest)?;
    target_triple::check(&manifest, target_triple)?;
    endpoint_drift::check(&manifest, declared_endpoints)?;
    let install_caps = caps::check_grant(&manifest, granted_caps)?;
    let capsule_id = capsule_id::derive(&manifest);
    Ok((VerifiedManifest { manifest, capsule_id }, install_caps))
}
