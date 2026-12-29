// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The bit the agent asks at its registry entry: ProcessSpawn, on a
//! development kernel alone, for MkToolRun of the Linux box its sealed tests
//! run in (linux_box.rs). It signs nothing, so it does not ask the pair of
//! start_caps.rs.

use crate::capabilities::Capability;

/// ProcessSpawn. The module is held to nonos-dev-attest (mod.rs), so no
/// release kernel compiles it.
pub(super) const fn tool_box_cap() -> u64 {
    Capability::ProcessSpawn.bit()
}
