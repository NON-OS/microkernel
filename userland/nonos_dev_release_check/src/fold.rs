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
//! Check 5: the trailer folds to the developer root exactly as the build
//! made it (nonos_dev_root tree.rs) and as the kernel folds a release at
//! start (src/security/dev_roots/release.rs): the capsule context of the
//! measurement, the capabilities and the policy epoch, at the app slot.

use nonos_attest_path::{capsule_context, slot_of, verify_v5, Kind};

use crate::refused::Refused;

/// The capsule policy epoch a build and the kernel fold under.
pub const EPOCH: u64 = nonos_dev_root::EPOCH;
/// The one slot of the tree of an app that holds a real leaf.
pub const APP_SLOT: u8 = 0;

/// Whether `trailer` folds to `root` for the program measured as
/// `measurement`, granted exactly `caps`.
pub fn folds(
    measurement: &[u8; 32],
    caps: u64,
    root: &[u8; 32],
    trailer: &[u8],
) -> Result<(), Refused> {
    if slot_of(trailer) != Some(APP_SLOT) {
        return Err(Refused::NotAppSlot);
    }
    let ctx = capsule_context(measurement, caps, EPOCH);
    match verify_v5(root, Kind::Capsule, &ctx, trailer) {
        true => Ok(()),
        false => Err(Refused::NoFold),
    }
}

/// Whether `trailer` folds to `root` for `program` itself. A publisher
/// checks its own build with it before it asks anything: the listing names
/// the hash of the program, and nothing else on that path reads it.
pub fn proves(program: &[u8], caps: u64, root: &[u8; 32], trailer: &[u8]) -> Result<(), Refused> {
    folds(blake3::hash(program).as_bytes(), caps, root, trailer)
}
