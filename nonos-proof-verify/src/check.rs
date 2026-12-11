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

//! The check itself: the four steps every gate runs, in the gates' order, with
//! the gates' own crates. Nothing here proves or folds on its own.

use nonos_attest_path::{parse_v4, root_words, verify, verify_v5, Kind, MAGIC, MAGIC_V5};
use nox_verify::statements::ATTEST;

pub use super::refused::Refused;

/// The depth every gate folds to (the POLICY_TREE_DEPTH of the kernel, the enroll
/// tool DEPTH).
pub const DEPTH: usize = 8;

/// What a trailer that passed carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof {
    /// A v4 trailer: the path folds to the root and the STARK verifies.
    Stark,
    /// A development trailer: the path alone, no STARK. Only a development
    /// image gates take it; a release refuses it.
    PathOnly,
    /// A capsule path folds to its native enrolment root.
    Native,
}

impl Proof {
    /// Whether a release may carry it: a STARK or a native path, never a
    /// development path.
    pub fn releases(self) -> bool {
        matches!(self, Proof::Stark | Proof::Native)
    }

    /// How the JSON report names it.
    pub fn tag(self) -> &'static str {
        match self {
            Proof::Stark => "stark",
            Proof::PathOnly => "path-only",
            Proof::Native => "native",
        }
    }
}

#[cfg(feature = "release-roots")]
impl crate::report::Outcome {
    /// Verified in a form a release may carry.
    pub fn releases(&self) -> bool {
        matches!(self, crate::report::Outcome::Verified(p) if p.releases())
    }
}

/// The kind number of the statement for a leaf kind, as the gates name it. A
/// padding leaf is never proven.
pub fn statement_kind(kind: Kind) -> Option<u64> {
    match kind {
        Kind::Kernel => Some(nox_verify::attest::KIND_KERNEL),
        Kind::Capsule => Some(nox_verify::attest::KIND_CAPSULE),
        Kind::Bootloader => Some(nox_verify::attest::KIND_BOOTLOADER),
        Kind::Pad => None,
    }
}

/// Check trailer `t` of `kind` against `root` for context `ctx`, as the gates
/// do: a strict v4 parse for this kind, the path folded to `root`, then the
/// STARK over the words of the statement built from `root` and `ctx`. With
/// `allow_path_only`, a development trailer (the v3 path alone) is folded the
/// same way and reported as `Proof::PathOnly`, never as a STARK.
pub fn check_v4(
    root: &[u8; 32],
    kind: Kind,
    ctx: &[u8],
    t: &[u8],
    allow_path_only: bool,
) -> Result<Proof, Refused> {
    if t.starts_with(&MAGIC_V5) {
        let boot = matches!(kind, Kind::Kernel | Kind::Bootloader);
        if boot && !allow_path_only {
            return Err(Refused::PathOnlyRefused);
        }
        let proof = if boot { Proof::PathOnly } else { Proof::Native };
        return verify_v5(root, kind, ctx, t).then_some(proof).ok_or(Refused::Path);
    }
    if t.starts_with(&MAGIC) {
        if !allow_path_only {
            return Err(Refused::PathOnlyRefused);
        }
        return verify(root, DEPTH, kind, ctx, t).then_some(Proof::PathOnly).ok_or(Refused::Path);
    }
    let v = parse_v4(t, kind, ATTEST.max_proof_bytes).ok_or(Refused::Malformed)?;
    if !verify(root, DEPTH, kind, ctx, v.path) {
        return Err(Refused::Path);
    }
    let words = root_words(root).ok_or(Refused::Root)?;
    let publics = statement_kind(kind)
        .and_then(|k| nox_verify::attest::words(words, ctx, k))
        .ok_or(Refused::Publics)?;
    super::stark::attestation(v.proof, &publics)
}
