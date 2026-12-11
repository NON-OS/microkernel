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
//! One app, one tree. The tree has a single real leaf, slot 0, for the
//! measurement of the program (BLAKE3 of its image) and exactly the
//! capabilities it requires, at the capsule policy epoch, as the seal enrolls
//! a capsule (nonos-stark-enroll native.rs). Every other slot is padding
//! drawn from a seed derived from that same leaf, so the root is a function
//! of the program and its capabilities alone: enrolling it on a machine
//! admits that one program with those capabilities, and nothing else, ever.
//! The trailer is the v5 path of slot 0 (NZKPATH2), checked with the fold
//! of the gates before it is handed out.

use alloc::vec::Vec;

use nonos_attest_path::{
    capsule_context, digest_to_bytes, encode_v5, leaf_at, pad_leaf, verify_v5, Kind, Poseidon,
    Tree, DEPTH_V5,
};

/// The capsule policy epoch the spawn gate builds its context with
/// (kernel security/capsule_attest/layout.rs, POLICY_EPOCH).
pub const EPOCH: u64 = 1;
/// The BLAKE3 key-derivation context of the padding seed.
pub const PAD_CONTEXT: &str = "NONOS nonos dev app tree padding v1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppProof {
    /// The developer root a second machine enrolls for this program.
    pub root: [u8; 32],
    /// The v5 trailer the spawn gate folds to that root.
    pub trailer: Vec<u8>,
}

fn pad_seed(measurement: &[u8; 32], caps: u64) -> [u8; 32] {
    let mut material = [0u8; 40];
    material[..32].copy_from_slice(measurement);
    material[32..].copy_from_slice(&caps.to_le_bytes());
    blake3::derive_key(PAD_CONTEXT, &material)
}

/// The tree, root and trailer for the program measured as `measurement`,
/// granted exactly `caps`; None only if the fold of the gate refuses what
/// was built, which a correct tree never gives.
pub fn app_proof(measurement: &[u8; 32], caps: u64) -> Option<AppProof> {
    let h = Poseidon::new();
    let ctx = capsule_context(measurement, caps, EPOCH);
    let seed = pad_seed(measurement, caps);
    let mut leaves: Vec<_> = (0..1u32 << DEPTH_V5).map(|i| pad_leaf(&h, &seed, i)).collect();
    leaves[0] = leaf_at(&h, Kind::Capsule, &ctx, 0)?;
    let tree = Tree::commit(&h, &leaves, DEPTH_V5)?;
    let root = digest_to_bytes(&tree.root()?);
    let trailer = encode_v5(&tree, 0)?;
    verify_v5(&root, Kind::Capsule, &ctx, &trailer).then_some(AppProof { root, trailer })
}

/// The proof of the program image `elf` as the spawn gate measures it
/// (BLAKE3-256 of the image), granted exactly `caps`.
pub fn app_proof_of(elf: &[u8], caps: u64) -> Option<AppProof> {
    app_proof(blake3::hash(elf).as_bytes(), caps)
}
