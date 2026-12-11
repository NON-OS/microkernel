// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The first-party tool capsules, built from this tree rather than from
//! crates.io.

extern crate alloc;

use alloc::vec::Vec;

use super::spec::ToolCapsule;

/// First-party tools built from this tree rather than crates.io, each in the
/// image only when its feature is, and each with the capabilities its own
/// manifest declares. They are offered whether or not the crates.io tools are
/// baked in, since they need no prebuilt binary.
pub(super) fn first_party_tools() -> Vec<ToolCapsule> {
    let mut tools = Vec::new();
    /*
     * The recon probe: a scope-checked HTTP probe for authorised testing. The
     * one tool that holds Network, which it needs for its sockets; the scope
     * file, its signature and the audit log bound what it does with it.
     */
    super::dev_tools::push(&mut tools);
    #[cfg(feature = "nonos-capsule-recon-probe")]
    {
        use crate::userspace::capsule_recon_probe as probe;
        tools.push(ToolCapsule {
            name: probe::SERVICE_NAME,
            service_port: probe::SERVICE_PORT,
            reply_inbox: probe::REPLY_INBOX,
            reply_port: probe::REPLY_PORT,
            elf: probe::embed::RECON_PROBE_ELF,
            cert: probe::embed::RECON_PROBE_NONOS_ID_CERT_BYTES,
            manifest: probe::embed::RECON_PROBE_MANIFEST_BYTES,
            attestation: probe::embed::RECON_PROBE_ATTESTATION_BYTES,
            caps: probe::CAPS,
        });
    }
    tools
}
