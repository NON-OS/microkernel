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

//! `LoadError`: why a runtime capsule load failed, from a bad manifest,
//! trust anchor or reserved name to spawn verdicts, caps beyond the parent,
//! busy endpoints, limits and the local and copy spawn rules.

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

// Why a runtime capsule load failed inside the loader. Spawn carries the verdict
// from the existing verified spawn path, so a store-sourced capsule is rejected
// for exactly the same reasons a baked one is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadError {
    Manifest,
    TrustAnchor,
    /// An endpoint name the image reserves, or outside the publisher.
    ReservedName,
    /// The ELF read from the store is empty: never a missing feature (B-02).
    EmptyImage,
    Spawn(SpawnError),
    /// The capsule would hold capabilities its parent lacks, and the parent
    /// is no launcher.
    BeyondParent,
    /// Every service and reply pair the manifest declares is already live.
    Busy,
    /// The caller already has as many live children, or sits as deep in its
    /// ancestry, as a spawned process may.
    Limit,
    /// A local-form spawn whose tag is not that of this machine, over this image
    /// and these caps, under a local-build root enrolled this session.
    NotLocalBuild,
    /// A local-form spawn asking for a bit outside LOCAL_CEILING.
    BeyondCeiling,
    /// A local-form spawn whose file root is not a path inside that of the caller.
    FileRoot,
    /// A copy-form spawn whose ELF is no program the gate proved this boot,
    /// or not the caller (admitted_copies).
    NotAdmittedCopy,
    /// A copy-form spawn from a parent that registers its service: a copy
    /// that answers the service is not served yet, and none is started
    /// without it in its place.
    CopyEndpoint,
    /// The `env=` words of a start header break the environment rule, or
    /// the words pass `ARGV_WORDS_MAX` (`TooBig`, E2BIG, as Linux answers).
    StartEnv(crate::process::core::start_env::EnvRefused),
    /// A word of the arguments is not text (`argv_text.rs`): EINVAL.
    Args,
}
