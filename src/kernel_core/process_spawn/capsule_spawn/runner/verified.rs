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

use crate::security::capsule_attest::MeasuredImage;
use crate::security::nonos_trust_anchor::NonosTrustAnchorPolicy;

use super::super::attested_parent::AttestedParent;
use super::super::launch_trace::Trace;
use super::super::spec::{CapsuleSpecVerified, SpawnError};
use super::install::{spawn_measured, InstallParams};
use super::preflight;
use super::start::{agrees, Start};

// Caps installed on the PCB come from the verified manifest, never from spec.requested_caps,
// which is only the upper bound the spawn site is willing to grant for optional caps.
pub fn spawn_verified(
    spec: &CapsuleSpecVerified<'_>,
    trust_anchor: &NonosTrustAnchorPolicy,
    now_ms: Option<u64>,
) -> Result<u32, SpawnError> {
    spawn_verified_as(
        spec,
        trust_anchor,
        now_ms,
        None,
        None,
        crate::process::stdio_route::Routes::DEFAULT,
    )
}

// As `spawn_verified`, parented to `on_behalf_of`, a kernel-attested pid, not
// the caller (the store load, with spawn-broker authority); holding `argv`.
pub(crate) fn spawn_verified_as(
    spec: &CapsuleSpecVerified<'_>,
    trust_anchor: &NonosTrustAnchorPolicy,
    now_ms: Option<u64>,
    on_behalf_of: Option<AttestedParent>,
    argv: Option<alloc::vec::Vec<alloc::string::String>>,
    stdio: crate::process::stdio_route::Routes,
) -> Result<u32, SpawnError> {
    spawn_verified_start(
        spec,
        trust_anchor,
        now_ms,
        on_behalf_of,
        argv,
        stdio,
        Start { tool: None, holder: None, toolchains: None },
    )
}

// As `spawn_verified_as`, carrying `start` beside the spec: a tool start is
// refused, before install, unless the signed namespace names its tree.
pub(crate) fn spawn_verified_start(
    spec: &CapsuleSpecVerified<'_>,
    trust_anchor: &NonosTrustAnchorPolicy,
    now_ms: Option<u64>,
    on_behalf_of: Option<AttestedParent>,
    argv: Option<alloc::vec::Vec<alloc::string::String>>,
    stdio: crate::process::stdio_route::Routes,
    start: Start,
) -> Result<u32, SpawnError> {
    crate::sys::bench::mark_named(b"capsule_spawn_start", spec.name.as_bytes());
    // No binary, certificate or manifest: an image built without this capsule.
    let embedded = [spec.elf, spec.nonos_id_cert_bytes, spec.manifest_bytes];
    if embedded.iter().all(|b| b.is_empty()) {
        return Err(SpawnError::FeatureDisabled);
    }
    super::profile_gate::check(spec.name)?;
    let trace = Trace::begin(spec.name);
    // Shadowed so no check reads `spec.elf`: only the image carries bytes.
    let (image, spec) = (MeasuredImage::of(spec.elf), spec.imageless());
    let preflighted = match preflight::run(&image, &spec, trust_anchor, now_ms, &trace) {
        Ok(preflighted) => preflighted,
        Err(err) => {
            crate::sys::bench::mark_named(b"capsule_verify_fail", spec.name.as_bytes());
            return Err(err);
        }
    };
    crate::sys::bench::mark_named(b"capsule_preflight_ok", spec.name.as_bytes());
    // A tool start is chosen by service name, the peer rule by namespace.
    if !agrees(start.tool.as_ref(), preflighted.tree) {
        crate::log::warn!("[CAP-DENY] tool start {}: the namespace names another tree", spec.name);
        return Err(SpawnError::ToolNamespace);
    }
    /*
     * The gate's record, the capsule's namespace and its spawn tier are
     * written inside install, before the pid can run, so its first call
     * already finds them.
     */
    let params = InstallParams {
        name: spec.name,
        service_port: spec.service_port,
        reply_inbox: spec.reply_inbox,
        reply_port: spec.reply_port,
        caps_bits: preflighted.install_caps,
        caps_envelope: preflighted.envelope,
        debug_tag: spec.debug_tag,
        on_behalf_of,
        gate: &preflighted,
        argv,
        stdio,
        trace: &trace,
        start,
    };
    spawn_measured(&image, &preflighted.proved, &params)
}
