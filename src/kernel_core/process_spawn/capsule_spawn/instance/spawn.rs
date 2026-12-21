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

//! One window instance of an app capsule (mod.rs): the endpoint table, the
//! embedded artifacts, and the spawn of the next free slot, with the holder
//! of its spawn site or none.

use super::super::{spawn_verified_start, CapsuleSpecVerified, SpawnError, Start};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};
use crate::services::registry::{lookup_port, lookup_service};
use crate::userspace::sign_holder::LocalSignHolder;

/// The service and reply endpoint of one extra window, each declared in the
/// manifest.
pub struct InstanceEndpoint {
    pub name: &'static str,
    pub port: u32,
    pub reply_inbox: &'static str,
    pub reply_port: u32,
}

/// The embedded artifacts of one app capsule plus its instance endpoint table.
pub struct InstanceSpawn {
    pub elf: &'static [u8],
    pub cert: &'static [u8],
    pub manifest: &'static [u8],
    pub attestation: &'static [u8],
    pub target_triple: &'static str,
    pub requested_caps: u64,
    pub instances: &'static [InstanceEndpoint],
    pub debug_tag: &'static [u8],
}

/// Open a window for this app and return the pid to focus, with no holder:
/// every app but the Terminal (capsule_terminal/spawn.rs).
pub fn spawn_next(app: &InstanceSpawn) -> Result<u32, SpawnError> {
    spawn_next_held(app, None)
}

/// Open a window for this app and return the pid to focus, `holder` moved
/// into the start beside the spec.
///
/// The returned pid is a freshly spawned instance when a declared slot was
/// free, and an already-running one when every slot is live. Both cases want
/// the same thing from the caller, the focus frame, so they are not told
/// apart: asking for a window the user already has is not an error, and the
/// honest answer to it is that window. A new instance is a fresh, fully
/// attested capsule. Closing its window exits it, which zeroizes its RAM and
/// frees the slot, so the next call reuses that slot with a brand new
/// capsule. The instance is marked ephemeral through its argv, which the app
/// skeleton reads to exit on close instead of idling.
pub(crate) fn spawn_next_held(
    app: &InstanceSpawn,
    holder: Option<LocalSignHolder>,
) -> Result<u32, SpawnError> {
    let free = app
        .instances
        .iter()
        .find(|e| lookup_service(e.name).is_none() && lookup_port(e.port).is_none());
    let Some(slot) = free else {
        // Every declared slot is live: hand back the pid of a window open, so
        // the caller restores, raises and focuses the window the user has.
        // The collision error is kept for a slot whose name or port is
        // registered but whose owner cannot be found: a leaked endpoint,
        // which silently focusing nothing would hide.
        return live_instance(app).ok_or(SpawnError::EndpointCollision);
    };
    let trust = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: slot.name,
        service_port: slot.port,
        reply_inbox: slot.reply_inbox,
        reply_port: slot.reply_port,
        elf: app.elf,
        nonos_id_cert_bytes: app.cert,
        manifest_bytes: app.manifest,
        attestation_trailer: app.attestation,
        target_triple: app.target_triple,
        requested_caps: app.requested_caps,
        debug_tag: app.debug_tag,
    };
    // As the boot spawn, no time: the certificate window is read the same.
    // The ephemeral tag is held from the first instruction, set inside the
    // spawn, so a closed tab leaves no resident capsule.
    let argv = alloc::vec![alloc::string::String::from(INSTANCE_ARG)];
    let (start, stdio) = (
        Start { tool: None, holder, toolchains: None },
        crate::process::stdio_route::Routes::DEFAULT,
    );
    spawn_verified_start(&spec, &trust, None, None, Some(argv), stdio, start)
}

/// The argv marker that tells the app skeleton it is an on-demand window
/// instance and must exit when its window closes.
const INSTANCE_ARG: &str = "--nonos-window-instance";

// The pid behind one of the declared slots, in table order, so the window
// handed back is the lowest-numbered one.
fn live_instance(app: &InstanceSpawn) -> Option<u32> {
    app.instances.iter().find_map(|e| lookup_service(e.name).map(|found| found.pid))
}
