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

//! The checks and the start of an image a spawn measured (ADR 0004, checks
//! page, steps 11 and 12): the trust checks of preflight over the image, the
//! tool rule, then `spawn_measured` under the verdict they made. A spawn
//! site with its image in the heap comes through `spawn_verified_start`; a
//! load staged in frames through `spawn_staged`, its run asked of the
//! quarantine again before the child first runs (`install/staged_run.rs`).

use alloc::string::String;
use alloc::vec::Vec;

use crate::process::stdio_route::Routes;
use crate::security::capsule_attest::MeasuredImage;
use crate::security::nonos_trust_anchor::NonosTrustAnchorPolicy;

use super::super::attested_parent::AttestedParent;
use super::super::launch_trace::Trace;
use super::super::spec::{CapsuleSpecImageless, SpawnError};
use super::install::{spawn_measured, InstallParams, StagedRun};
use super::preflight;
use super::start::{agrees, Start};

/// What a start of an image reads beside the trust anchor: the image, the
/// spec with no image, the staged run it lies in, if any, and its trace.
pub(crate) type Launch<'l, 'a> =
    (&'l MeasuredImage<'a>, &'l CapsuleSpecImageless<'a>, Option<StagedRun>, &'l Trace);

/// A load staged in frames, started from its image over the run (steps 11
/// and 12), parented to `on_behalf_of` and holding `argv`.
#[cfg(feature = "nonos-staged-load")]
pub(crate) fn spawn_staged(
    image: &MeasuredImage<'_>,
    spec: &CapsuleSpecImageless<'_>,
    staged: StagedRun,
    trust_anchor: &NonosTrustAnchorPolicy,
    now_ms: Option<u64>,
    on_behalf_of: Option<AttestedParent>,
    argv: Option<Vec<String>>,
) -> Result<u32, SpawnError> {
    super::profile_gate::check(spec.name)?;
    let trace = Trace::begin(spec.name);
    let start = Start { tool: None, holder: None, toolchains: None };
    let launch = (image, spec, Some(staged), &trace);
    spawn_image(launch, trust_anchor, now_ms, on_behalf_of, argv, Routes::DEFAULT, start)
}

pub(super) fn spawn_image(
    (image, spec, staged, trace): Launch<'_, '_>,
    trust_anchor: &NonosTrustAnchorPolicy,
    now_ms: Option<u64>,
    on_behalf_of: Option<AttestedParent>,
    argv: Option<Vec<String>>,
    stdio: Routes,
    start: Start,
) -> Result<u32, SpawnError> {
    let preflighted = match preflight::run(image, spec, trust_anchor, now_ms, trace) {
        Ok(preflighted) => preflighted,
        Err(err) => {
            crate::sys::bench::mark_named(b"capsule_verify_fail", spec.name.as_bytes());
            return Err(err);
        }
    };
    crate::sys::bench::mark_named(b"capsule_preflight_ok", spec.name.as_bytes());
    // A tool start is chosen by service name, the peer rule by namespace.
    if !agrees(start.tool.as_ref(), preflighted.tree) {
        let line =
            alloc::format!("[CAP-DENY] tool start {}: the namespace names another tree", spec.name);
        crate::sys::serial::cap_deny(&line);
        return Err(SpawnError::ToolNamespace);
    }
    /*
     * The record of the gate, the namespace of the capsule and its spawn
     * tier are written inside install, before the pid can run, so its
     * first call already finds them.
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
        trace,
        start,
        staged,
    };
    spawn_measured(image, &preflighted.proved, &params)
}
