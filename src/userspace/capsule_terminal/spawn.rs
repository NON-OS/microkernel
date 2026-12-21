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

use super::embed::{
    TERMINAL_ATTESTATION_BYTES, TERMINAL_ELF, TERMINAL_MANIFEST_BYTES, TERMINAL_NONOS_ID_CERT_BYTES,
};
use super::instances::TERMINAL_INSTANCES;
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{
    spawn_next_held, spawn_verified_start, CapsuleSpecVerified, InstanceSpawn, SpawnError, Start,
};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};
use crate::userspace::sign_holder::LocalSignHolder;

const SERVICE_NAME: &str = "app.terminal";
const SERVICE_PORT: u32 = 4722;
const REPLY_INBOX: &str = "endpoint.app.terminal.reply";
const REPLY_PORT: u32 = 4723;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

// One ceiling for the boot instance and every window: attestation binds it.
fn terminal_caps() -> u64 {
    Capability::CoreExec.bit()
        | Capability::IPC.bit()
        | Capability::Network.bit()
        | Capability::Memory.bit()
        | Capability::Crypto.bit()
        | Capability::FileSystem.bit()
        | Capability::GraphicsDisplayQuery.bit()
        | Capability::GraphicsSurfaceCreate.bit()
        // `market` asks the system to install, as the Marketplace window does.
        | Capability::AppInstall.bit()
        // A launcher: `nox install` loads and its tools run with their own caps.
        | Capability::SpawnWindow.bit()
        | crate::capabilities::serial_debug_cap()
        | dev_build_caps()
}

/// LocalSign, ProcessSpawn and Keyring, for a development kernel alone:
/// `nonos dev build` tags what it built, `nonos dev run` starts it and
/// `nonos dev publish` asks the keyring for the developer key. Only a
/// development seal puts them in the terminal manifest
/// (CAPSULE_DEV_OPTIONAL_CAPS); a release terminal asks for none.
const fn dev_build_caps() -> u64 {
    if cfg!(feature = "nonos-dev-attest") {
        Capability::LocalSign.bit() | Capability::ProcessSpawn.bit() | Capability::Keyring.bit()
    } else {
        0
    }
}

// Spawn the next free terminal window on demand. Same signed artifacts as boot,
// a fresh pid, and thus its own compositor window; the Terminal holder of
// LocalSign, as at boot (the parent a tool start admits, tool_parent.rs).
pub fn spawn_terminal_instance() -> Result<u32, SpawnError> {
    let app = InstanceSpawn {
        elf: TERMINAL_ELF,
        cert: TERMINAL_NONOS_ID_CERT_BYTES,
        manifest: TERMINAL_MANIFEST_BYTES,
        attestation: TERMINAL_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: terminal_caps(),
        instances: TERMINAL_INSTANCES,
        debug_tag: b"[TERMINAL-INSTANCE] elf error:",
    };
    spawn_next_held(&app, Some(LocalSignHolder::terminal()))
}

pub fn spawn_terminal_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: TERMINAL_ELF,
        nonos_id_cert_bytes: TERMINAL_NONOS_ID_CERT_BYTES,
        manifest_bytes: TERMINAL_MANIFEST_BYTES,
        attestation_trailer: TERMINAL_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: terminal_caps(),
        debug_tag: b"",
    };
    let start = Start { tool: None, holder: Some(LocalSignHolder::terminal()), toolchains: None };
    let stdio = crate::process::stdio_route::Routes::DEFAULT;
    let pid = spawn_verified_start(&spec, &trust_anchor, None, None, None, stdio, start)?;
    state::set_alive(pid);
    Ok(())
}
