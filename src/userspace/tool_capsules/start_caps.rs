// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The bits a tool of a tool tree asks at its registry entry (ADR 0006, the
//! entry page of the plan): LocalSign and ProcessSpawn, on a development
//! kernel alone. Only a development seal offers them in the manifest of
//! cc-test, rustc-test and go-test (CAPSULE_DEV_OPTIONAL_CAPS), and the mask
//! of the install words takes both from a tool the kernel starts
//! (security/local_build/sign_mask.rs).

use crate::capabilities::Capability;

/// LocalSign and ProcessSpawn. The module is held to nonos-dev-attest
/// (mod.rs), so no release kernel compiles it: an entry outside that gate
/// that names it does not build.
pub(super) const fn tool_start_caps() -> u64 {
    Capability::LocalSign.bit() | Capability::ProcessSpawn.bit()
}

/// The pair is the one a release kernel takes from every tool start
/// (release_strip.rs): a build that holds this module does not compile when
/// the two differ.
const _: () = assert!(tool_start_caps() == super::release_strip::RELEASE_STRIPPED);
