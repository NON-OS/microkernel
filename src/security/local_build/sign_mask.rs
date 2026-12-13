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

//! The mask of the install words (ADR 0006, the mask page): the bits that
//! install clears from the caps, the grant bound and the declared word of a
//! process before any other rule reads them, so no grant can give one back.
//! Pure, so a proof crate mounts it; install_caps.rs alone asks it, with a
//! kind read off the token of the start, and takes its words from `words`.

use super::holder_kind::HolderKind;
use super::start_rule::{StartedBy, LOCAL_SIGN, PROCESS_SPAWN};
use crate::security::workbench::rule::caps::spawn_word;
use crate::userspace::tool_capsules::release_strip::start_request;

/// The prefix of every signed namespace of a tool.
pub const TOOL_PREFIX: &str = "systems.nonos.tool.";

/// Whether `namespace`, the namespace the seal of a manifest carries, is
/// that of a tool.
pub fn is_tool_namespace(namespace: &str) -> bool {
    namespace.starts_with(TOOL_PREFIX)
}

/// The bits to clear from the three words of a process installed by a
/// spawn site of kind `kind`, read off the token of its start, as a tool
/// started by `tool`, of a tool namespace or not, of a namespace with a
/// tool tree or not. On a kernel without nonos-dev-attest every process
/// of a tool namespace loses both, by any route and whoever started it:
/// the pair no release tool start asks (release_strip.rs). Else a tool a
/// caller started keeps both bits, and any other process loses LocalSign
/// unless a holder installs it outside a tool namespace, and ProcessSpawn
/// in a namespace with a tool tree.
pub fn cleared(
    kind: Option<HolderKind>,
    tool: Option<StartedBy>,
    tool_namespace: bool,
    tree: bool,
) -> u64 {
    // What a start may not ask in this build: the pair on release, none on dev.
    let release = if tool_namespace { !start_request(u64::MAX) } else { 0 };
    if tool == Some(StartedBy::Caller) {
        return release;
    }
    let sign = if kind.is_none() || tool_namespace { LOCAL_SIGN } else { 0 };
    let spawn = if tree { PROCESS_SPAWN } else { 0 };
    sign | spawn | release
}

/// Each bit `cleared` may answer, with the name its `[CAP-DENY]` line gives.
pub const NAMED: [(u64, &str); 2] = [(LOCAL_SIGN, "LocalSign"), (PROCESS_SPAWN, "ProcessSpawn")];

/// The words install_caps writes, and the bits the mask took from them.
pub struct Words {
    /// The caps after the mask and the workbench rule, before the profile.
    pub caps: u64,
    /// The installed word, the grant bound and the declared word.
    pub installed: u64,
    pub bound: u64,
    pub declared: u64,
    /// Each bit `clear` took from the caps or the envelope.
    pub taken: u64,
}

/// The one arithmetic of the install words: `clear` struck from the caps
/// and the envelope first, so no word holds a cleared bit, then the
/// workbench rule with the grants of `member`, then the boot `profile`.
/// The bound holds the installed word, so no grant inside it gives back
/// what the mask took.
pub fn words(
    clear: u64,
    caps: u64,
    envelope: u64,
    member: Option<u64>,
    profile: impl Fn(u64) -> u64,
) -> Words {
    let taken = (caps | envelope) & clear;
    let caps = spawn_word(false, caps & !clear, member);
    let declared = spawn_word(false, envelope & !clear, member);
    let installed = profile(caps);
    Words { caps, installed, bound: profile(declared) | installed, declared, taken }
}
