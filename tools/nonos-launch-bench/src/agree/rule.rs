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

//! The rule a verifier refused by, in words common to both verifiers.

use nonos_capsule_sign::error::SignError;

use crate::crypto::asymmetric::alg_id::AlgId;
use crate::security::capsule_manifest::ManifestVerifyError as M;
use crate::security::nonos_id_cert::IdCertVerifyError as C;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    Decode,
    EpochStale,
    CertSerialRevoked,
    NonosIdRevoked,
    NotYetValid,
    Expired,
    TrustAnchorPolicy,
    TrustAnchorSignature(&'static str),
    CertIdMismatch,
    NamespaceOutsideCert,
    CapsAboveCeiling,
    PublisherPolicy,
    PublisherKeyRevoked,
    PublisherSignature(&'static str),
    PayloadHash,
    TargetTriple,
    EndpointDrift,
    GrantOutsideManifest,
}

pub fn label(alg: AlgId) -> &'static str {
    match alg {
        AlgId::Ed25519 => "ed25519",
        AlgId::MlDsa44 => "mldsa44",
        AlgId::MlDsa65 => "mldsa65",
        AlgId::MlDsa87 => "mldsa87",
    }
}

pub fn of_kernel_cert(e: C) -> Rule {
    match e {
        C::Decode(_) => Rule::Decode,
        C::TrustAnchorPolicy => Rule::TrustAnchorPolicy,
        C::TrustAnchorBadSig(a) => Rule::TrustAnchorSignature(label(a)),
        C::EpochStale => Rule::EpochStale,
        C::Revoked => Rule::CertSerialRevoked,
        C::NonosIdRevoked => Rule::NonosIdRevoked,
        C::Expired => Rule::Expired,
        C::NotYetValid => Rule::NotYetValid,
    }
}

pub fn of_kernel_manifest(e: M) -> Rule {
    match e {
        M::Decode(_) => Rule::Decode,
        M::NonosIdCertIdMismatch => Rule::CertIdMismatch,
        M::NamespaceOutsideCert => Rule::NamespaceOutsideCert,
        M::CapsExceedCeiling => Rule::CapsAboveCeiling,
        M::PublisherPolicy => Rule::PublisherPolicy,
        M::PublisherKeyRevoked => Rule::PublisherKeyRevoked,
        M::PublisherBadSig(a) => Rule::PublisherSignature(label(a)),
        M::PayloadHashMismatch => Rule::PayloadHash,
        M::TargetTripleMismatch => Rule::TargetTriple,
        M::EndpointDeclDrift => Rule::EndpointDrift,
        M::GrantOutsideManifest => Rule::GrantOutsideManifest,
    }
}

/// Every SignError that is not a Verify one is a refusal to decode: a
/// count, a length or a key shape the decoders refuse.
pub fn of_sign(e: SignError) -> Rule {
    match e {
        SignError::VerifyTrustAnchorPolicy => Rule::TrustAnchorPolicy,
        SignError::VerifyTrustAnchorBadSig(a) => Rule::TrustAnchorSignature(a),
        SignError::VerifyEpochStale => Rule::EpochStale,
        SignError::VerifyCertRevoked => Rule::CertSerialRevoked,
        SignError::VerifyNonosIdRevoked => Rule::NonosIdRevoked,
        SignError::VerifyExpired => Rule::Expired,
        SignError::VerifyNotYetValid => Rule::NotYetValid,
        SignError::VerifyNonosIdCertIdMismatch => Rule::CertIdMismatch,
        SignError::VerifyNamespaceOutsideCert => Rule::NamespaceOutsideCert,
        SignError::VerifyCapsExceedCeiling => Rule::CapsAboveCeiling,
        SignError::VerifyPublisherPolicy => Rule::PublisherPolicy,
        SignError::VerifyPublisherKeyRevoked => Rule::PublisherKeyRevoked,
        SignError::VerifyPublisherBadSig(a) => Rule::PublisherSignature(a),
        SignError::VerifyPayloadHashMismatch => Rule::PayloadHash,
        SignError::VerifyTargetTripleMismatch => Rule::TargetTriple,
        SignError::VerifyEndpointDeclDrift => Rule::EndpointDrift,
        _ => Rule::Decode,
    }
}
