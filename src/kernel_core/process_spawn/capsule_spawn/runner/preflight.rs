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

use crate::security::capsule_manifest::{
    verify_with_publisher_measured, DeclaredEndpoint, EndpointKind,
};
use crate::security::nonos_id_cert::{
    decode as decode_id_cert, verify as verify_id_cert, IdCertVerifyError, NONOS_PRODUCTION_POLICY,
};
use crate::security::nonos_trust_anchor::NonosTrustAnchorPolicy;

use super::super::launch_trace::{Phase, Trace};
use super::super::spec::{CapsuleSpecVerified, SpawnError};
use super::{attest_gate::attest_gate, preflighted::Preflighted};

pub(crate) fn run(
    spec: &CapsuleSpecVerified,
    trust_anchor: &NonosTrustAnchorPolicy,
    now_ms: Option<u64>,
    trace: &Trace,
) -> Result<Preflighted, SpawnError> {
    let cert = decode_id_cert(spec.nonos_id_cert_bytes)
        .map_err(|e| SpawnError::NonosIdCertRejected(IdCertVerifyError::Decode(e)))?;
    let verified_id =
        verify_id_cert(spec.nonos_id_cert_bytes, trust_anchor, &NONOS_PRODUCTION_POLICY, now_ms)?;
    trace.mark(Phase::CertVerified);

    let declared = [
        DeclaredEndpoint { kind: EndpointKind::Service, port: spec.service_port, name: spec.name },
        DeclaredEndpoint {
            kind: EndpointKind::Reply,
            port: spec.reply_port,
            name: spec.reply_inbox,
        },
    ];

    /*
     * The image is measured once: the manifest payload hash and the
     * attestation digest are the same BLAKE3 of the same bytes.
     */
    let measured = crate::security::capsule_attest::measure::measure(spec.elf);
    let verification = verify_with_publisher_measured(
        spec.manifest_bytes,
        spec.nonos_id_cert_bytes,
        &cert,
        &verified_id,
        trust_anchor,
        &NONOS_PRODUCTION_POLICY,
        &measured,
        spec.target_triple,
        spec.requested_caps,
        &declared,
    )?;
    trace.mark(Phase::ManifestVerified);
    let install_caps = verification.1;
    // The image ceiling binds every capsule: over it, no spawn.
    let ceiling = crate::security::image_ceiling::ceiling();
    if crate::security::image_ceiling::gate(install_caps, ceiling).is_err() {
        crate::security::image_ceiling::report(spec.name, install_caps);
        return Err(SpawnError::ImageCeiling);
    }
    let ipc_peers = super::peers_gate::peers(&verification.0.manifest, spec.name)?;
    let capsule_id = verification.0.capsule_id;
    let required_caps = verification.0.manifest.required_caps;
    let envelope = (required_caps | verification.0.manifest.optional_caps) & ceiling;
    let namespace = verification.0.manifest.namespace_str();
    let namespace_hash = *blake3::hash(namespace.as_bytes()).as_bytes();
    let (proved, system) = match super::tier::classify(namespace) {
        super::tier::Tier::Enrolled => (attest_gate(spec, required_caps, &measured)?, true),
        super::tier::Tier::Publisher => (
            super::publisher_gate::publisher_gate(spec, namespace, required_caps, &measured)?,
            false,
        ),
    };
    trace.mark(Phase::Attested);
    let required = required_caps;
    Ok(Preflighted {
        install_caps,
        envelope,
        proved,
        capsule_id,
        namespace_hash,
        system,
        ipc_peers,
        measured,
        required,
        tree: crate::security::local_build::tool_trees::tree_of(namespace),
        tool_namespace: crate::security::local_build::sign_mask::is_tool_namespace(namespace),
    })
}
