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

//! The lab run of a test image: the probe, spawned once at boot with the
//! lab's arguments, against the host side of QEMU's user network (10.0.2.2),
//! which is the only address the seeded lab scope allows. Its report goes to
//! the serial log through the Debug capability a serial-debug build grants.

use alloc::string::String;
use alloc::vec::Vec;

use super::embed::{
    RECON_PROBE_ATTESTATION_BYTES, RECON_PROBE_ELF, RECON_PROBE_MANIFEST_BYTES,
    RECON_PROBE_NONOS_ID_CERT_BYTES,
};
use super::{CAPS, REPLY_INBOX, REPLY_PORT, SERVICE_NAME, SERVICE_PORT};
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

const LAB_ARGV: &[&str] = &[
    "recon_probe",
    "--scope",
    "/home/nonos/recon/scope.toml",
    "--audit",
    "/home/nonos/recon/audit.jsonl",
    "--esegui",
    "--conferma",
    "--json",
    "http://10.0.2.2:18082/",
];

pub fn run_lab() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;

    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: RECON_PROBE_ELF,
        nonos_id_cert_bytes: RECON_PROBE_NONOS_ID_CERT_BYTES,
        manifest_bytes: RECON_PROBE_MANIFEST_BYTES,
        attestation_trailer: RECON_PROBE_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: CAPS | crate::capabilities::serial_debug_cap(),
        debug_tag: b"",
    };
    let argv: Vec<String> = LAB_ARGV.iter().map(|a| String::from(*a)).collect();
    capsule_spawn::spawn_verified_with_argv(&spec, &trust_anchor, None, argv)?;
    Ok(())
}
