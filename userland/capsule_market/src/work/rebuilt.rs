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
//! Whether the package of a release was rebuilt elsewhere to its exact
//! bytes, or withdrawn by a jury: for each proof anchor word of the signed
//! release, `reproduced(anchor, package hash)` and the claim of that pair
//! (`claimOf`) on NoxReleaseRegistry, read through settle and kept here
//! (rebuilt_read.rs). A refuted claim withdraws the release whatever else
//! is read; otherwise any word reproduced is enough. A word that is no
//! anchor of the registry reads not reproduced and no claim. Pure.

use nonos_market_proto::Rebuilt;
use nonos_marketplace_abi::CapsuleRelease;

use super::cache::{Read, WorkCache};

/// Readings kept, the oldest leaving first: two for each anchor word.
pub const REBUILT_MAX: usize = 64;
/// A reading this old is read again when next asked for: a jury can still
/// refute a digest that was reproduced.
pub const REBUILT_REFRESH_AFTER: u64 = 1_800;

/// One reading: `reproduced` of the pair, or, with `claim`, its claim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RebuiltKey {
    pub chain: u64,
    pub anchor: [u8; 32],
    pub digest: [u8; 32],
    pub claim: bool,
}

/// `yes` is reproduced, or for a claim, refuted by a jury.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RebuiltRow {
    pub key: RebuiltKey,
    pub yes: bool,
    pub read_at: u64,
}

impl WorkCache {
    /// What the registry says of the package of `release`: its proof
    /// anchor words, its package hash, on `chain` or else the chain the
    /// listing is sold on. No chain is no anchor to read.
    pub fn rebuilt_release(&mut self, release: &CapsuleRelease, chain: u64, now: u64) -> Rebuilt {
        let anchors = release.ext.as_ref().map_or(&[][..], |e| e.proof_anchors.as_slice());
        self.rebuilt(chain, anchors, release.package_hash, now)
    }

    /// What the registry says of `digest` under the anchors, queuing each
    /// reading that is missing or due, as many as the queue holds.
    pub fn rebuilt(
        &mut self,
        chain: u64,
        anchors: &[[u8; 32]],
        digest: [u8; 32],
        now: u64,
    ) -> Rebuilt {
        if chain == 0 || digest == [0; 32] || anchors.iter().all(|a| *a == [0; 32]) {
            return Rebuilt::NoAnchor;
        }
        let (mut reproduced, mut refuted, mut unread) = (false, false, false);
        for &anchor in anchors.iter().filter(|a| **a != [0; 32]) {
            for claim in [false, true] {
                let key = RebuiltKey { chain, anchor, digest, claim };
                let row = self.rebuilt.iter().find(|r| r.key == key).copied();
                if row.is_none_or(|r| now.saturating_sub(r.read_at) >= REBUILT_REFRESH_AFTER) {
                    self.want(Read::Rebuilt(key));
                }
                match (row, claim) {
                    (Some(r), false) => reproduced |= r.yes,
                    (Some(r), true) => refuted |= r.yes,
                    (None, _) => unread = true,
                }
            }
        }
        match (refuted, reproduced, unread) {
            (true, _, _) => Rebuilt::Withdrawn,
            (false, true, _) => Rebuilt::Reproduced,
            (false, false, true) => Rebuilt::Unread,
            (false, false, false) => Rebuilt::NotReproduced,
        }
    }

    pub(super) fn keep_rebuilt(&mut self, key: RebuiltKey, yes: bool, now: u64) {
        self.rebuilt.retain(|r| r.key != key);
        if self.rebuilt.len() >= REBUILT_MAX {
            if let Some((i, _)) = self.rebuilt.iter().enumerate().min_by_key(|(_, r)| r.read_at) {
                self.rebuilt.remove(i);
            }
        }
        self.rebuilt.push(RebuiltRow { key, yes, read_at: now });
    }
}
