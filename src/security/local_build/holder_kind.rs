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

//! Which spawn site installed a process with LocalSign (ADR 0006, the hold
//! page): the kind a `LocalSignHolder` carries and the start record keeps.
//! Pure, so a proof crate mounts it without the token
//! (src/userspace/sign_holder.rs).

/// The three spawn sites that make a holder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HolderKind {
    /// The install role of the Linux personality.
    LinuxInstall,
    /// The Terminal, at its boot spawn and at each window.
    Terminal,
    /// The std::process proof.
    SpawnProof,
}

/// Whether a process installed with `kind` may start a tool of a tool tree:
/// the Terminal holder alone, by spawn site; no holder, the install role and
/// spawn_proof are refused (from_vfs/load/tool_parent.rs).
pub fn starts_tools(kind: Option<HolderKind>) -> bool {
    matches!(kind, Some(HolderKind::Terminal))
}

/// Whether the person types to what a process installed with `kind` starts:
/// the Terminal, by spawn site. It gives no right; the stdin of such a run
/// waits for them (tool_capsules/runs.rs).
pub fn types_for_person(kind: Option<HolderKind>) -> bool {
    matches!(kind, Some(HolderKind::Terminal))
}
