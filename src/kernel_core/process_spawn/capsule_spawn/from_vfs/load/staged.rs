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

//! A load of the installer staged in frames (ADR 0004, checks page): the
//! refusals of step 6, which need no digest and run on the records alone
//! before a frame is claimed, and the start of steps 11 and 12, where the
//! manifest checks run again, then the trust checks on the image over the
//! run and the start, the run asked of the quarantine before the child runs.

use alloc::string::String;
use alloc::vec::Vec;

use super::super::error::LoadError;
use super::named::named;
use crate::kernel_core::process_spawn::capsule_spawn::runner::profile_check;
use crate::kernel_core::process_spawn::capsule_spawn::{
    spawn_staged, AttestedParent, CapsuleSpecVerified, StagedRun,
};
use crate::security::capsule_attest::MeasuredImage;
use crate::security::capsule_manifest::decode as decode_manifest;
use crate::security::nonos_trust_anchor::NonosTrustAnchorPolicy;

/// The records of a staged load, as the kernel copied them (step 5).
pub(crate) struct StagedRecords<'a> {
    pub cert: &'a [u8],
    pub manifest: &'a [u8],
    pub trailer: &'a [u8],
    pub args: &'a [u8],
}

/// What step 6 hands on to the start: the trust anchor the trust checks
/// read, and the arguments, the start environment checked. Made only by
/// `refusals`, so no start runs without them. The clock is read again at
/// the start: the stage between can outlast the validity of a certificate.
pub(crate) struct Cleared {
    trust: NonosTrustAnchorPolicy,
    argv: Option<Vec<String>>,
}

/// Step 6: every refusal that needs no digest, on the records alone: the
/// manifest and its names, the arguments and their start environment, the
/// trust anchor and the boot profile.
pub(crate) fn refusals(
    records: &StagedRecords<'_>,
    requested_caps: u64,
    on_behalf_of: Option<AttestedParent>,
) -> Result<Cleared, LoadError> {
    let manifest = decode_manifest(records.manifest).map_err(|_| LoadError::Manifest)?;
    let named = named(&manifest, requested_caps, on_behalf_of)?;
    let argv = super::args::argv_of(records.args)?;
    let trust = super::trust::trust()?;
    profile_check(named.service.0).map_err(LoadError::Spawn)?;
    Ok(Cleared { trust, argv })
}

/// Steps 11 and 12: the manifest checks of step 6 again, then the trust
/// checks on `image` and the start, parented to `on_behalf_of`.
pub(crate) fn start(
    records: &StagedRecords<'_>,
    image: &MeasuredImage<'_>,
    (requested_caps, on_behalf_of): (u64, Option<AttestedParent>),
    staged: StagedRun,
    cleared: Cleared,
) -> Result<u32, LoadError> {
    let manifest = decode_manifest(records.manifest).map_err(|_| LoadError::Manifest)?;
    let named = named(&manifest, requested_caps, on_behalf_of)?;
    let spec = CapsuleSpecVerified {
        name: named.service.0,
        service_port: named.service.1,
        reply_inbox: named.reply.0,
        reply_port: named.reply.1,
        elf: &[],
        nonos_id_cert_bytes: records.cert,
        manifest_bytes: records.manifest,
        attestation_trailer: records.trailer,
        // The target the kernel was built for: the manifest's own triple
        // is what is checked, so it is never the side it is checked against.
        target_triple: env!("NONOS_USER_TARGET"),
        requested_caps: named.requested,
        debug_tag: b"[RUNTIME-LOAD] elf error:",
    };
    let Cleared { trust, argv } = cleared;
    let (spec, now_ms) = (spec.imageless(), super::trust::now_ms());
    spawn_staged(image, &spec, staged, &trust, now_ms, on_behalf_of, argv).map_err(LoadError::Spawn)
}
