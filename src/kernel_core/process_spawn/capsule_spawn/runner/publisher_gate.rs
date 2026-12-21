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

//! `publisher_gate`: a publisher capsule runs only outside system names and
//! with a verifying attestation trailer; `takes_system_name` says whether
//! a service or reply name belongs to the system.

use super::super::spec::{CapsuleSpecImageless, SpawnError};
use crate::security::capsule_attest::{MeasuredImage, Proved};

pub(crate) fn publisher_gate(
    spec: &CapsuleSpecImageless<'_>,
    namespace: &str,
    attest_caps: u64,
    image: &MeasuredImage<'_>,
) -> Result<Proved, SpawnError> {
    if !matches!(super::tier::classify(namespace), super::tier::Tier::Publisher) {
        return Err(SpawnError::AttestationRejected);
    }
    if takes_system_name(spec.name, spec.reply_inbox) {
        return Err(SpawnError::EndpointCollision);
    }
    /*
     * A publisher capsule runs only with a trailer that verifies under the
     * vendor root or a root the person enrolled: a v5 path bound to its slot in
     * a release (path.rs). The same gate refuses a capsule that carries none.
     */
    super::attest_gate::attest_gate(spec, attest_caps, image)
}

/// Whether a publisher capsule names a service or reply endpoint the
/// system holds: one the capsules of the image declare, running or not, or
/// one under a root or in a form only the system takes. The spawn gate and
/// MkCapsuleVerify both ask this (NKA-2026-027).
pub(crate) fn takes_system_name(service: &str, reply: &str) -> bool {
    use crate::services::registry::{is_reserved_form, is_system_name};
    let system = |n: &str| is_system_name(n) || is_reserved_form(n);
    system(service) || system(reply)
}
