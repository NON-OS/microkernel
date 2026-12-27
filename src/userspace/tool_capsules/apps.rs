// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tools `userland/apps.list` names. The block between the generated
//! markers is written by `tools/nonos-app` from that list, the single
//! source of truth. Adding a tool is `nonos-app add <crate>`, not a hand
//! edit. The command-line installer, registered by hand, follows the block.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use super::spec::ToolCapsule;

/// Every tool `userland/apps.list` names, then the command-line installer,
/// each binary embedded.
pub(super) fn listed_tools() -> Vec<ToolCapsule> {
    vec![
        // nonos-app:begin (generated; do not edit by hand)
        #[cfg(feature = "nonos-capsule-grex")]
        tool_capsule!(
            "tool.grex",
            4900,
            "endpoint.tool.grex.reply",
            4901,
            "../../../target/upstream-grex/bin/grex",
            "grex"
        ),
        #[cfg(feature = "nonos-capsule-dotenv-linter")]
        tool_capsule!(
            "tool.dotenv-linter",
            4902,
            "endpoint.tool.dotenv-linter.reply",
            4903,
            "../../../target/upstream-dotenv-linter/bin/dotenv-linter",
            "dotenv-linter"
        ),
        #[cfg(feature = "nonos-capsule-pastel")]
        tool_capsule!(
            "tool.pastel",
            4904,
            "endpoint.tool.pastel.reply",
            4905,
            "../../../target/upstream-pastel/bin/pastel",
            "pastel"
        ),
        #[cfg(feature = "nonos-capsule-jsonxf")]
        tool_capsule!(
            "tool.jsonxf",
            4906,
            "endpoint.tool.jsonxf.reply",
            4907,
            "../../../target/upstream-jsonxf/bin/jsonxf",
            "jsonxf"
        ),
        #[cfg(feature = "nonos-capsule-tokei")]
        tool_capsule!(
            "tool.tokei",
            4910,
            "endpoint.tool.tokei.reply",
            4911,
            "../../../target/upstream-tokei/bin/tokei",
            "tokei"
        ),
        #[cfg(feature = "nonos-capsule-huniq")]
        tool_capsule!(
            "tool.huniq",
            4912,
            "endpoint.tool.huniq.reply",
            4913,
            "../../../target/upstream-huniq/bin/huniq",
            "huniq"
        ),
        #[cfg(feature = "nonos-capsule-csview")]
        tool_capsule!(
            "tool.csview",
            4914,
            "endpoint.tool.csview.reply",
            4915,
            "../../../target/upstream-csview/bin/csview",
            "csview"
        ),
        #[cfg(feature = "nonos-capsule-libc-test")]
        tool_capsule!(
            "tool.libc-test",
            5214,
            "endpoint.tool.libc-test.reply",
            5215,
            "../../../target/upstream-libc-test/bin/libc-test",
            "libc-test",
            0x15D
        ),
        #[cfg(feature = "nonos-capsule-cpython")]
        tool_capsule!(
            "tool.cpython",
            5212,
            "endpoint.tool.cpython.reply",
            5213,
            "../../../target/upstream-cpython/bin/cpython",
            "cpython",
            0x15D
        ),
        #[cfg(feature = "nonos-capsule-ripgrep")]
        tool_capsule!(
            "tool.ripgrep",
            4820,
            "endpoint.tool.ripgrep.reply",
            4821,
            "../../../target/upstream-rg/bin/rg",
            "rg"
        ),
        #[cfg(feature = "nonos-capsule-sd")]
        tool_capsule!(
            "tool.sd",
            4822,
            "endpoint.tool.sd.reply",
            4823,
            "../../../target/upstream-sd/bin/sd",
            "sd"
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
    ]
}
