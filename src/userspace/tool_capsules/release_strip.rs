// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What a tool start asks of the spawn gate (ADR 0006, the entry page of the
//! plan). On a kernel without nonos-dev-attest every tool start asks its
//! declared caps without LocalSign and ProcessSpawn, whatever set them: a
//! registry entry, a `caps |=` of a tool list, or a const named from outside
//! the tool lists. Both start routes of this module form their request here:
//! `ToolCapsule::spawn_with_args` (spec.rs), which every registry entry
//! takes, and the model fetcher (model_fetch/spawn.rs); the MkToolRun bound
//! (run.rs) weighs the same request. The mask of the install words
//! (security/local_build/sign_mask.rs) takes what it strips from every process
//! of a tool namespace, by any route, so no grant gives it back. Held apart so
//! `kernel_proofs` mounts it.

use crate::capabilities::Capability;

/// The bits a release kernel takes from every tool start.
pub(crate) const RELEASE_STRIPPED: u64 =
    Capability::LocalSign.bit() | Capability::ProcessSpawn.bit();

/// `caps` as a start asks them: whole on a development kernel (`dev`), and
/// without LocalSign and ProcessSpawn on any other.
pub(crate) const fn strip(caps: u64, dev: bool) -> u64 {
    if dev {
        caps
    } else {
        caps & !RELEASE_STRIPPED
    }
}

/// What a tool start asks for an entry that declares `caps`, in this build.
pub(crate) const fn start_request(caps: u64) -> u64 {
    strip(caps, cfg!(feature = "nonos-dev-attest"))
}
