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
//! bytes: `reproduced(anchor, package hash)` on NoxReleaseRegistry for each
//! proof anchor word of the signed release, read through settle and kept
//! here. Any word true is enough; a word that is no anchor of the registry
//! reads false. Pure.

use nonos_market_proto::Rebuilt;
use nonos_marketplace_abi::CapsuleRelease;

use super::cache::{Read, WorkCache};

/// Readings kept, the oldest leaving first.
pub const REBUILT_MAX: usize = 64;
/// A reading this old is read again when next asked for: a jury can still
/// refute a digest that was reproduced.
pub const REBUILT_REFRESH_AFTER: u64 = 1_800;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RebuiltKey {
    pub chain: u64,
    pub anchor: [u8; 32],
    pub digest: [u8; 32],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RebuiltRow {
    pub key: RebuiltKey,
    pub reproduced: bool,
    pub read_at: u64,
}

impl WorkCache {
    /// What the registry says of the package of `release` on `chain`: its
    /// proof anchor words, its package hash. No chain is no anchor to read.
    pub fn rebuilt_release(
        &mut self,
        release: &CapsuleRelease,
        chain: Option<u64>,
        now: u64,
    ) -> Rebuilt {
        let anchors = release.ext.as_ref().map_or(&[][..], |e| e.proof_anchors.as_slice());
        match chain {
            Some(chain) => self.rebuilt(chain, anchors, release.package_hash, now),
            None => Rebuilt::NoAnchor,
        }
    }

    /// What the registry says of `digest` under the anchors, queuing a read
    /// of each that is missing or due, as many as the queue holds.
    pub fn rebuilt(
        &mut self,
        chain: u64,
        anchors: &[[u8; 32]],
        digest: [u8; 32],
        now: u64,
    ) -> Rebuilt {
        let words = anchors.iter().filter(|a| **a != [0; 32]);
        if chain == 0 || digest == [0; 32] || anchors.iter().all(|a| *a == [0; 32]) {
            return Rebuilt::NoAnchor;
        }
        let (mut reproduced, mut unread) = (false, false);
        for &anchor in words {
            let key = RebuiltKey { chain, anchor, digest };
            let row = self.rebuilt.iter().find(|r| r.key == key).copied();
            if row.is_none_or(|r| now.saturating_sub(r.read_at) >= REBUILT_REFRESH_AFTER) {
                self.want(Read::Rebuilt(key));
            }
            match row {
                Some(r) => reproduced |= r.reproduced,
                None => unread = true,
            }
        }
        match (reproduced, unread) {
            (true, _) => Rebuilt::Reproduced,
            (false, true) => Rebuilt::Unread,
            (false, false) => Rebuilt::NotReproduced,
        }
    }

    /// Keep one answer: a single ABI bool word, anything else dropped.
    pub(super) fn put_rebuilt(&mut self, key: RebuiltKey, words: &[[u8; 32]], now: u64) {
        let [word] = words else { return };
        let (high, last) = word.split_at(31);
        let reproduced = match (high.iter().all(|b| *b == 0), last) {
            (true, [0]) => false,
            (true, [1]) => true,
            _ => return,
        };
        self.rebuilt.retain(|r| r.key != key);
        if self.rebuilt.len() >= REBUILT_MAX {
            if let Some((i, _)) = self.rebuilt.iter().enumerate().min_by_key(|(_, r)| r.read_at) {
                self.rebuilt.remove(i);
            }
        }
        self.rebuilt.push(RebuiltRow { key, reproduced, read_at: now });
    }
}
