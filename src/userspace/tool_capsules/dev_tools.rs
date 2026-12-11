// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The tools a development image carries and a release image never names.

extern crate alloc;

use alloc::vec::Vec;

use super::spec::ToolCapsule;

/// Add the development tools this build enables. A release build, or a kernel
/// without the feature of the tool, adds none.
#[cfg(not(all(feature = "nonos-dev-attest", feature = "nonos-capsule-wasm")))]
pub(super) fn push(_tools: &mut Vec<ToolCapsule>) {}

/// wasm, the WebAssembly runtime (userland/nonos_wasm): a development image
/// alone. Its signed artifacts exist only where a development seal signed the
/// dev set, so neither a release build nor a kernel without
/// nonos-capsule-wasm names them.
#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-wasm"))]
pub(super) fn push(tools: &mut Vec<ToolCapsule>) {
    tools.push(tool_capsule!(
        "tool.wasm",
        5218,
        "endpoint.tool.wasm.reply",
        5219,
        "../../../target/upstream-wasm/bin/wasm",
        "wasm"
    ));
}
