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

//! `spawn_login_capsule` starts the login and lock screen as `login` on port
//! 4416 through the verified spawn path.

use super::embed::{
    LOGIN_ATTESTATION_BYTES, LOGIN_ELF, LOGIN_MANIFEST_BYTES, LOGIN_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "login";
const SERVICE_PORT: u32 = 4416;
const REPLY_INBOX: &str = "endpoint.login.reply";
const REPLY_PORT: u32 = 4417;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");
// IPC and Memory, the surface bit its lock screen needs, and Keyring for the
// keyring it asks; it asks the compositor its size, not the kernel, so no
// display query.
// userland/capsule_login/Capsule.mk carries the same set.
const REQUIRED_CAPS: u64 = Capability::IPC.bit()
    | Capability::Memory.bit()
    | Capability::GraphicsSurfaceCreate.bit()
    | Capability::Keyring.bit();

pub fn spawn_login_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: LOGIN_ELF,
        nonos_id_cert_bytes: LOGIN_NONOS_ID_CERT_BYTES,
        manifest_bytes: LOGIN_MANIFEST_BYTES,
        attestation_trailer: LOGIN_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: REQUIRED_CAPS,
        debug_tag: b"",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
