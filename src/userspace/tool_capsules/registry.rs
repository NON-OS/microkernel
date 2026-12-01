// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The list of embedded tool capsules. The block between the generated markers
//! is written by `tools/nonos-app` from `userland/apps.list`, the single
//! source of truth. Adding a tool is `nonos-app add <crate>`, not a hand edit.

extern crate alloc;

#[cfg(feature = "nonos-tool-capsules")]
use alloc::vec;
use alloc::vec::Vec;

use super::spec::ToolCapsule;

/// The name the terminal's `linux` command runs. It names no embedded tool:
/// it is the Linux personality the kernel runs itself, so it is named here
/// beside the generated list rather than in `userland/apps.list`.
pub(super) const LINUX_TOOL: &[u8] = b"tool.linux";

/// The same, for a `--box` naming destinations: the personality in the one
/// terminal role that holds Network (capsule_linux::spawn_terminal_net).
pub(super) const LINUX_NET_TOOL: &[u8] = b"tool.linux.net";

/// Every embedded tool capsule, generated from `userland/apps.list`. Off the
/// `nonos-tool-capsules` feature (core builds that do not cross-compile the
/// tool binaries) the list is empty, so nothing is `include_bytes`d.
#[cfg(not(feature = "nonos-tool-capsules"))]
pub(super) fn embedded_tools() -> Vec<ToolCapsule> {
    first_party_tools()
}

#[cfg(feature = "nonos-tool-capsules")]
pub(super) fn embedded_tools() -> Vec<ToolCapsule> {
    let mut tools = vec![
        // nonos-app:begin (generated; do not edit by hand)
        tool_capsule!(
            "tool.grex",
            4900,
            "endpoint.tool.grex.reply",
            4901,
            "../../../target/upstream-grex/bin/grex",
            "grex"
        ),
        tool_capsule!(
            "tool.dotenv-linter",
            4902,
            "endpoint.tool.dotenv-linter.reply",
            4903,
            "../../../target/upstream-dotenv-linter/bin/dotenv-linter",
            "dotenv-linter"
        ),
        tool_capsule!(
            "tool.pastel",
            4904,
            "endpoint.tool.pastel.reply",
            4905,
            "../../../target/upstream-pastel/bin/pastel",
            "pastel"
        ),
        tool_capsule!(
            "tool.jsonxf",
            4906,
            "endpoint.tool.jsonxf.reply",
            4907,
            "../../../target/upstream-jsonxf/bin/jsonxf",
            "jsonxf"
        ),
        tool_capsule!(
            "tool.tokei",
            4910,
            "endpoint.tool.tokei.reply",
            4911,
            "../../../target/upstream-tokei/bin/tokei",
            "tokei"
        ),
        tool_capsule!(
            "tool.huniq",
            4912,
            "endpoint.tool.huniq.reply",
            4913,
            "../../../target/upstream-huniq/bin/huniq",
            "huniq"
        ),
        tool_capsule!(
            "tool.csview",
            4914,
            "endpoint.tool.csview.reply",
            4915,
            "../../../target/upstream-csview/bin/csview",
            "csview"
        ),
        tool_capsule!(
            "tool.libc-test",
            4992,
            "endpoint.tool.libc-test.reply",
            4993,
            "../../../target/upstream-libc-test/bin/libc-test",
            "libc-test",
            0x15D
        ),
        tool_capsule!(
            "tool.cpython",
            5212,
            "endpoint.tool.cpython.reply",
            5213,
            "../../../target/upstream-cpython/bin/cpython",
            "cpython",
            0x15D
        ),
        // nonos-app:end
        /*
         * First-party, hand-registered: the command-line installer. Not a
         * crates.io tool and not in apps.list, so it sits outside the
         * generated block, and it declares the authority the window version
         * has: disks, the boot image, entropy and the attestation verdict;
         * its restart is asked of capsule_power.
         */
        #[cfg(feature = "nonos-capsule-install-cli")]
        tool_capsule!(
            "tool.install",
            4934,
            "endpoint.tool.install.reply",
            4935,
            concat!(
                "../../../userland/tool_install/target/",
                env!("NONOS_USER_TARGET"),
                "/release/install-cli"
            ),
            "install-cli",
            crate::userspace::capsule_install::CLI_CAPS
        ),
    ];
    tools.extend(first_party_tools());
    tools
}

/// First-party tools built from this tree rather than crates.io, each in the
/// image only when its feature is, and each with the capabilities its own
/// manifest declares. They are offered whether or not the crates.io tools are
/// baked in, since they need no prebuilt binary.
fn first_party_tools() -> Vec<ToolCapsule> {
    #[allow(unused_mut)]
    let mut tools = Vec::new();
    /*
     * The recon probe: a scope-checked HTTP probe for authorised testing. The
     * one tool that holds Network, which it needs for its sockets; the scope
     * file, its signature and the audit log bound what it does with it.
     */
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
