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

//! What a sync committee signs: the header root bound to the mainnet chain
//! and to the fork in force at the signature slot, so a signature from
//! another chain or fork never verifies here.

use crate::error::LightError;
use crate::ssz::pair;

/// hash_tree_root of the mainnet genesis validators.
pub const GENESIS_VALIDATORS_ROOT: [u8; 32] = [
    0x4b, 0x36, 0x3d, 0xb9, 0x4e, 0x28, 0x61, 0x20, 0xd7, 0x6e, 0xb9, 0x05, 0x34, 0x0f, 0xdd, 0x4e,
    0x54, 0xbf, 0xe9, 0xf0, 0x6b, 0xf3, 0x3f, 0xf6, 0xcf, 0x5a, 0xd2, 0x7f, 0x51, 0x1b, 0xfe, 0x95,
];

const DOMAIN_SYNC_COMMITTEE: [u8; 4] = [7, 0, 0, 0];
pub const SLOTS_PER_EPOCH: u64 = 32;
pub const SLOTS_PER_PERIOD: u64 = 8192;

/// Mainnet forks from Electra on, by first epoch: Electra and Fulu. A later
/// fork signs with a version not here, so its headers fail to verify until
/// the table learns it.
const FORKS: [(u64, [u8; 4]); 2] = [(364_032, [5, 0, 0, 0]), (411_392, [6, 0, 0, 0])];

pub fn period(slot: u64) -> u64 {
    slot / SLOTS_PER_PERIOD
}

/// The fork version in force at `slot`.
pub fn fork_version(slot: u64) -> Result<[u8; 4], LightError> {
    let epoch = slot / SLOTS_PER_EPOCH;
    FORKS.iter().rev().find(|(first, _)| epoch >= *first).map(|(_, v)| *v).ok_or(LightError::Fork)
}

/// The root a committee signs for a header with root `header_root`, signed
/// at `signature_slot`: the fork is the one of the slot before it.
pub fn signing_root(header_root: &[u8; 32], signature_slot: u64) -> Result<[u8; 32], LightError> {
    let version = fork_version(signature_slot.saturating_sub(1))?;
    let mut version_leaf = [0; 32];
    if let Some(head) = version_leaf.get_mut(..4) {
        head.copy_from_slice(&version);
    }
    let fork_data = pair(&version_leaf, &GENESIS_VALIDATORS_ROOT);
    let mut domain = [0; 32];
    let (kind, rest) = domain.split_at_mut(4);
    kind.copy_from_slice(&DOMAIN_SYNC_COMMITTEE);
    if let Some(tail) = fork_data.get(..28) {
        rest.copy_from_slice(tail);
    }
    Ok(pair(header_root, &domain))
}
