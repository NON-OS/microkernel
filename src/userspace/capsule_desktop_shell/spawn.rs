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

//! `spawn_desktop_shell_capsule` starts the desktop shell as `desktop_shell`
//! on port 4410 through the verified spawn path.

use super::embed::{
    DESKTOP_SHELL_ATTESTATION_BYTES, DESKTOP_SHELL_ELF, DESKTOP_SHELL_MANIFEST_BYTES,
    DESKTOP_SHELL_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "desktop_shell";
const SERVICE_PORT: u32 = 4410;
const REPLY_INBOX: &str = "endpoint.desktop_shell.reply";
const REPLY_PORT: u32 = 4411;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_desktop_shell_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: DESKTOP_SHELL_ELF,
        nonos_id_cert_bytes: DESKTOP_SHELL_NONOS_ID_CERT_BYTES,
        manifest_bytes: DESKTOP_SHELL_MANIFEST_BYTES,
        attestation_trailer: DESKTOP_SHELL_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::CoreExec.bit()
            | Capability::IPC.bit()
            | Capability::Network.bit()
            | Capability::Memory.bit()
            | Capability::FileSystem.bit()
            | Capability::GraphicsSurfaceCreate.bit()
            | crate::capabilities::serial_debug_cap()
            // Authority to open extra terminal/browser windows on demand.
            | Capability::SpawnWindow.bit()
            // The passphrase of the lock screen, checked by the keyring.
            | Capability::Keyring.bit(),
        debug_tag: b"",
    };
    let pid = capsule_spawn::spawn_verified_with_argv(&spec, &trust_anchor, None, tools_word())?;
    state::set_alive(pid);
    Ok(())
}

/// The argv of the shell: one word, `tools=` and the service names of the
/// embedded tools joined by commas, so its Launchpad leaves out a tile whose
/// tool this image does not carry.
fn tools_word() -> alloc::vec::Vec<alloc::string::String> {
    alloc::vec![tools_arg(&crate::userspace::tool_capsules::embedded_names())]
}

/// `tools=` and `names` joined by commas.
pub(super) fn tools_arg(names: &[&str]) -> alloc::string::String {
    let mut word = alloc::string::String::from("tools=");
    for (i, name) in names.iter().enumerate() {
        if i > 0 {
            word.push(',');
        }
        word.push_str(name);
    }
    word
}
